#![feature(const_trait_impl)]

mod cartridge;
mod common;
mod cpu;
mod decode;
mod instructions;
mod interrupt;
mod joypad;
mod mmu;
mod ppu;
mod serial;
mod stacktrace;
mod timer;

pub mod registers;

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use cartridge::Cartridge;
use common::*;
use cpu::*;
use interrupt::*;
use joypad::{Joypad, JoypadKey};
use mmu::*;
use ppu::*;
use serial::*;
use stacktrace::*;
use timer::Timer;

use minifb::{Key, Window, WindowOptions};

pub const SCREEN_W: usize = 160;
pub const SCREEN_H: usize = 144;
const SCREEN_SCALE: usize = 4;
const SCREEN_SCALE_1D: usize = SCREEN_SCALE.isqrt();
const SCALED_SCREEN_W: usize = SCREEN_W * SCREEN_SCALE_1D;
const SCALED_SCREEN_H: usize = SCREEN_H * SCREEN_SCALE_1D;
pub const MASTER_CLOCK: usize = 4_194_304; // TCycles per second
pub const MASTER_SYSTEM_RATIO: usize = 4;
pub const SYSTEM_CLOCK: usize = MASTER_CLOCK / MASTER_SYSTEM_RATIO; // MCycles per second
const TARGET_FPS: usize = 60;
const TCYCLES_PER_FRAME: TCycle = (MASTER_CLOCK as f64 / TARGET_FPS as f64).round() as TCycle;

pub type MCycle = u16;
pub type TCycle = u32;

pub trait ToTCycle {
    fn to_tcycle(self) -> TCycle;
}

impl ToTCycle for MCycle {
    fn to_tcycle(self) -> TCycle {
        self as TCycle * MASTER_SYSTEM_RATIO as TCycle
    }
}

#[derive(Default, Clone, Copy)]
struct DmaTransfer {
    in_progress: bool,
    start: u8,
    progress: u16,
}

impl DmaTransfer {
    fn start(&mut self, start: u8) {
        self.in_progress = true;
        self.start = start;
        self.progress = 0;
    }

    fn stop(&mut self) {
        *self = Self::default();
    }

    pub fn get_start(&self) -> Option<u8> {
        self.in_progress.then_some(self.start)
    }

    fn tick(&mut self, pe: &mut Peripherals) {
        if !self.in_progress {
            return;
        }
        let src_start = (self.start as u16) << 8;
        let oam_start = oam_range!().start();
        let val = pe.read8_unchecked(src_start + self.progress);
        pe.write8_unchecked(oam_start + self.progress, val);
        self.progress += 1;
        if self.progress >= oam_range!().span() as u16 {
            self.stop();
        }
    }
}

struct Screen {
    window: Window,
    buf: Box<[u32; SCREEN_W * SCREEN_H * SCREEN_SCALE]>,
}

impl Screen {
    fn new(title: &str) -> Self {
        let mut window = Window::new(
            title,
            SCREEN_W * SCREEN_SCALE,
            SCREEN_H * SCREEN_SCALE,
            WindowOptions::default(),
        )
        .unwrap();
        window.set_target_fps(TARGET_FPS);

        Screen {
            window,
            buf: boxed_1d(),
        }
    }

    fn handle_input(&mut self, pe: &mut Peripherals) -> bool {
        let joypad_keys = [
            (Key::Right, JoypadKey::Right),
            (Key::Up, JoypadKey::Up),
            (Key::Left, JoypadKey::Left),
            (Key::Down, JoypadKey::Down),
            (Key::Z, JoypadKey::A),
            (Key::X, JoypadKey::B),
            (Key::Space, JoypadKey::Select),
            (Key::Enter, JoypadKey::Start),
        ];

        for (key, joypad_key) in joypad_keys {
            if self.window.is_key_down(key) {
                pe.joypad.press(&mut pe.inter, joypad_key);
                pe.inter.raise(InterruptFlags::JOYPAD);
            } else {
                pe.joypad.release(joypad_key);
            }
        }

        if self.window.is_key_down(Key::Escape) {
            return false;
        }

        self.window.is_open()
    }

    fn draw(&mut self, ppu: &Ppu) {
        for (i, rgb) in ppu.buf.iter().enumerate() {
            let [r, g, b] = *rgb;
            let px = u32::from_le_bytes([r, g, b, 0xFF]);

            let scaled_x = (i % SCREEN_W) * SCREEN_SCALE_1D;
            let scaled_y = (i / SCREEN_W) * SCREEN_SCALE_1D;

            for dy in 0..SCREEN_SCALE_1D {
                for dx in 0..SCREEN_SCALE_1D {
                    let screen_x = scaled_x + dx;
                    let screen_y = scaled_y + dy;
                    let screen_idx = screen_y * SCALED_SCREEN_W + screen_x;
                    self.buf[screen_idx] = px;
                }
            }
        }

        self.window
            .update_with_buffer(self.buf.as_ref(), SCALED_SCREEN_W, SCALED_SCREEN_H)
            .unwrap();
    }
}

pub struct Wram(Box<[u8; Self::SIZE]>);

impl Wram {
    const SIZE: usize = wram_range!().span();

    fn addr_to_idx(addr: u16) -> usize {
        addr as usize & (Self::SIZE - 1)
    }

    pub fn read8(&self, addr: u16) -> u8 {
        self.0[Self::addr_to_idx(addr)]
    }

    pub fn write8(&mut self, addr: u16, val: u8) {
        self.0[Self::addr_to_idx(addr)] = val;
    }
}

impl Default for Wram {
    fn default() -> Self {
        Wram(boxed_1d())
    }
}

pub struct Peripherals {
    pub cartridge: Cartridge,
    pub ppu: Ppu,
    pub inter: Interrupts,
    pub joypad: Joypad,
    pub timer: Timer,
    pub serial: Serial,
    pub wram: Wram,
    pub hram: Box<[u8; hram_range!().span()]>,
    pub on_breakpoint: Option<Box<dyn FnOnce()>>,
    pub ticks_count: usize,    
    dma_transfer: DmaTransfer,
}

fn new_peripherals_and_cpu(
    cartridge_path: impl AsRef<Path>,
    bootrom: Option<&str>,
    serial_io: Option<SerialIo>,
) -> (Peripherals, Cpu) {
    let cartridge = Cartridge::new(cartridge_path.as_ref(), bootrom).unwrap();
    let has_bootrom = bootrom.is_some();
    let inter = if has_bootrom {
        Interrupts::default()
    } else {
        Interrupts::post_dmg()
    };
    let joypad = if has_bootrom {
        Joypad::default()
    } else {
        Joypad::post_dmg()
    };
    let timer = if has_bootrom {
        Timer::default()
    } else {
        Timer::post_dmg()
    };
    let ppu = if has_bootrom {
        Ppu::default()
    } else {
        Ppu::post_dmg()
    };

    let pe = Peripherals {
        cartridge,
        ppu,
        inter,
        joypad,
        timer,
        serial: Serial::new(serial_io.unwrap_or(Rc::new(RefCell::new(NoSerialCableIo)))),
        wram: Wram::default(),
        hram: boxed_1d(),
        dma_transfer: DmaTransfer::default(),
        on_breakpoint: None,
        ticks_count: 0,
    };
    let cpu = Cpu::new(has_bootrom, pe.cartridge.checksum);

    init_stack_tracing(cartridge_path.as_ref());

    (pe, cpu)
}

pub struct Gameboy {
    pub pe: Peripherals,
    pub cpu: Cpu,
    screen: Option<Screen>,
}

impl Gameboy {
    pub fn new_with_screen(cartridge_path: impl AsRef<Path>, bootrom: Option<&str>) -> Self {
        let (pe, cpu) = new_peripherals_and_cpu(
            cartridge_path,
            bootrom,
            Some(Rc::new(RefCell::new(NoSerialCableIo))),
        );
        let screen = Screen::new(&pe.cartridge.title);
        Gameboy {
            pe,
            cpu,
            screen: Some(screen),
        }
    }

    pub fn new_headless(
        cartridge_path: impl AsRef<Path>,
        bootrom: Option<&str>,
        serial_io: Option<SerialIo>,
    ) -> Self {
        let (pe, cpu) = new_peripherals_and_cpu(cartridge_path, bootrom, serial_io);
        Gameboy {
            pe,
            cpu,
            screen: None,
        }
    }

    pub fn step(&mut self) -> TCycle {
        let pe = &mut self.pe;
        let prev_count = pe.ticks_count;
        self.cpu.step(pe);
        (pe.ticks_count - prev_count) as TCycle
    }

    pub fn game_loop(&mut self) {
        let mut screen = self.screen.take().unwrap();

        while screen.handle_input(&mut self.pe) {
            let mut cycles = 0;
            while cycles < TCYCLES_PER_FRAME {
                let stepped = self.step();
                cycles = cycles.wrapping_add(stepped);
            }
            screen.draw(&self.pe.ppu);
        }
    }
}

impl Peripherals {
    fn dma_transfer_tick(&mut self) {
        let mut dma_transfer = self.dma_transfer;
        dma_transfer.tick(self);
        self.dma_transfer = dma_transfer;
    }

    fn tick(&mut self) {
        self.ticks_count += 1;
        self.dma_transfer_tick();
        self.ppu.tick(&mut self.inter);
        self.timer.tick(&mut self.inter);
        self.serial.tick(&mut self.inter);
    }
}
