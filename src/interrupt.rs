use std::{
    fmt::Display,
    ops::{Deref, DerefMut},
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct InterruptFlags(u8);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Interrupts {
    pub enable: u8,
    pub flags: InterruptFlags,
}

#[rustfmt::skip]
impl InterruptFlags {
    pub const VBLANK:  u8 = 1 << 0;
    pub const LCD:     u8 = 1 << 1;
    pub const TIMER:   u8 = 1 << 2;
    pub const SERIAL:  u8 = 1 << 3;
    pub const JOYPAD:  u8 = 1 << 4;
    pub const BITMASK: u8 = Self::VBLANK | Self::LCD | Self::TIMER | Self::SERIAL | Self::JOYPAD;
}

impl Display for Interrupts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "INT: {:04X}",
            u16::from_be_bytes([self.enable, *self.flags])
        )
    }
}

impl Deref for InterruptFlags {
    type Target = u8;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for InterruptFlags {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Interrupts {
    pub fn post_dmg() -> Self {
        Interrupts {
            flags: InterruptFlags(0xE1),
            ..Default::default()
        }
    }

    pub fn enabled(&self) -> u8 {
        self.enable & *self.flags & InterruptFlags::BITMASK
    }

    pub fn raise(&mut self, flag: u8) {
        *self.flags |= flag;
    }

    pub fn lower(&mut self, flag: u8) {
        *self.flags &= !flag;
    }
}
