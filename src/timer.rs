use std::{
    fmt::Display,
    ops::{Deref, DerefMut},
};

use crate::*;

const DIV_CLOCK: usize = 16_384;
const SYSTEM_DIV_RATIO: usize = SYSTEM_CLOCK / DIV_CLOCK;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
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
    div: u16,           // DIV: Divide register
    tima: u8,           // TIMA: Timer counter
    tma: u8,            // TMA: Timer modulo
    tac: TimerControl,  // TAC: Timer control
    pending: bool,      // pending overflow
    prev_pending: bool, // `pending` from previous tick. necessary to handle the fact that ticks and writes are emulated separately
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
            div: 0xAB * SYSTEM_DIV_RATIO as u16,
            ..Default::default()
        }
    }

    fn enabled(&self) -> bool {
        *self.tac & TimerControl::ENABLE != 0
    }

    fn modulo(&self) -> MCycle {
        match *self.tac & TimerControl::HZMASK {
            TimerControl::HZ256 => 256,
            TimerControl::HZ4 => 4,
            TimerControl::HZ16 => 16,
            TimerControl::HZ64 => 64,
            _ => unreachable!(),
        }
    }

    fn check(&self) -> bool {
        // the GB doesn't actually check the modulo but checks the zeroing of the bit before the modulo
        // this accounts for "bugs" like zeroing DIV when line was high, causing spurious increments
        (self.div & (self.modulo() >> 1)) != 0
    }

    fn increment(&mut self) {
        let (tima, pending) = self.tima.overflowing_add(1);
        self.tima = tima;
        self.pending = pending;
    }

    pub fn tick(&mut self, inter: &mut Interrupts) {
        self.prev_pending = self.pending;
        let prev_check = self.check();
        self.div = self.div.wrapping_add(1);
        if self.pending {
            self.tima = self.tma;
            self.pending = false;
            inter.raise(InterruptFlags::TIMER);
        } else if self.enabled() && prev_check && !self.check() {
            self.increment();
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

    pub fn write8(&mut self, addr: u16, val: u8) {
        match addr {
            Timer::DIV_ADDR => {
                if self.enabled() && self.check() {
                    self.increment();
                }
                self.div = 0;
            }
            Timer::TIMA_ADDR => {
                if !self.prev_pending {
                    self.pending = false; // writing on "pending" cycle, nullifies the increment
                    self.tima = val;
                }
            }
            Timer::TMA_ADDR => {
                self.tma = val;
                if self.prev_pending {
                    self.tima = val;
                }
            }
            Timer::TAC_ADDR => {
                let prev = self.check();
                *self.tac = val;
                // spurious increment:
                // based on the schematics on pandocs the check should be
                // `prev && self.enabled() && !self.check()`
                // yet the mooneye test suite is supposedly tested on real hardware and only the current version
                // see: https://gbdev.io/pandocs/Timer_Obscure_Behaviour.html
                if prev && !(self.enabled() && self.check()) {
                    self.increment();
                }
            }
            _ => unreachable!(),
        }
    }
}
