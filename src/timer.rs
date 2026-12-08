use std::fmt::Display;
use std::ops::{Deref, DerefMut};

use crate::*;

const DIV_CLOCK: usize = 16_384;
const SYSTEM_DIV_RATIO: usize = SYSTEM_CLOCK / DIV_CLOCK;

#[derive(Debug, Default, Clone, Copy)]
struct TimerControl(u8);

#[rustfmt::skip]
impl TimerControl {
    const HZ256: u8  = 0b00000000;
    const HZ4: u8    = 0b00000001;
    const HZ16: u8   = 0b00000010;
    const HZ64: u8   = 0b00000011;
    const HZMASK: u8 = 0b00000011;
    const ENABLE: u8 = 0b00000100;
    const UNUSED: u8 = 0b11111000;
}

impl Deref for TimerControl {
    type Target = u8;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for TimerControl {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Timer {
    div: u16,          // DIV: Divide register
    tima: u8,          // TIMA: Timer counter
    tma: u8,           // TMA: Timer modulo
    tac: TimerControl, // TAC: Timer control
    line_high: bool,   // falling-edge detector state
    pending: bool,     // pending overflow
}

impl Display for Timer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "DIV: {:04X}, TAC: {:02X}, TIMA: {:02X}, TMA: {:02X}",
            self.div, *self.tac, self.tima, self.tma
        )
    }
}

impl PartialEq for Timer {
    fn eq(&self, other: &Self) -> bool {
        // self.div == other.div
        self.tima == other.tima && self.tma == other.tma && *self.tac == *other.tac
    }
}

impl Timer {
    const DIV_ADDR: u16 = 0xFF04;
    const TIMA_ADDR: u16 = 0xFF05;
    const TMA_ADDR: u16 = 0xFF06;
    const TAC_ADDR: u16 = 0xFF07;

    pub fn post_dmg() -> Self {
        Self {
            div: 0xAB,
            ..Default::default()
        }
    }

    pub fn read8(&self, addr: u16) -> u8 {
        match addr {
            Timer::DIV_ADDR => (self.div / SYSTEM_DIV_RATIO as u16) as u8,
            Timer::TIMA_ADDR => self.tima,
            Timer::TMA_ADDR => self.tma,
            Timer::TAC_ADDR => TimerControl::UNUSED | *self.tac,
            _ => unreachable!(),
        }
    }

    pub fn write8(&mut self, _inter: &mut Interrupts, addr: u16, val: u8) {
        match addr {
            Timer::DIV_ADDR => {
                self.div = 0;
                self.check_inter();
            }
            Timer::TIMA_ADDR => self.tima = val,
            Timer::TMA_ADDR => self.tma = val,
            Timer::TAC_ADDR => {
                *self.tac = val;
                self.check_inter();
            }
            _ => unreachable!(),
        }
    }

    fn enabled(&self) -> bool {
        *self.tac & TimerControl::ENABLE != 0
    }

    fn modulo(&self) -> TCycle {
        let mcycles: MCycle = match *self.tac & TimerControl::HZMASK {
            TimerControl::HZ256 => 256,
            TimerControl::HZ4 => 4,
            TimerControl::HZ16 => 16,
            TimerControl::HZ64 => 64,
            _ => unreachable!(),
        };
        mcycles.to_tcycle()
    }

    fn check(&self) -> bool {
        // the GB doesn't actually check the modulo but checks the zeroing of the bit before the modulo
        // this accounts for "bugs" like zeroing DIV when line was high, causing spurious increments
        let bit = (self.modulo() >> 1) as u16;
        (self.div & bit) != 0
    }

    fn flush(&mut self, inter: &mut Interrupts) {
        if self.pending {
            self.tima = self.tma;
            inter.raise(InterruptFlags::TIMER);
            self.pending = false;
        }
    }

    fn check_inter(&mut self) {
        // line going low due to `!enabled()` is DMG-only
        let line_high = self.enabled() && self.check();
        if self.line_high && !line_high {
            match self.tima.checked_add(1) {
                Some(val) => self.tima = val,
                None => {
                    self.tima = 0;
                    self.pending = true;
                }
            }
        }
        self.line_high = line_high;
    }

    pub fn tick(&mut self, inter: &mut Interrupts, cycles: TCycle) {
        // this: https://gbdev.io/pandocs/Timer_Obscure_Behaviour.html
        // shows DIV as a 14bit counter of MCycles, so i use a 16bit counter of TCycles
        for _ in 0..cycles {
            self.div = self.div.wrapping_add(1);
            self.flush(inter);
            self.check_inter();
        }
    }
}
