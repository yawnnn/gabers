use std::fmt::Display;

#[derive(Debug, Clone, Copy)]
pub enum Reg8 {
    A,
    B,
    C,
    D,
    E,
    F,
    H,
    L,
}

#[derive(Debug, Clone, Copy)]
pub enum Reg16 {
    AF,
    BC,
    DE,
    HL,
}

impl Reg16 {
    fn to_le_r8s(self) -> [Reg8; 2] {
        match self {
            Reg16::AF => [Reg8::F, Reg8::A],
            Reg16::BC => [Reg8::C, Reg8::B],
            Reg16::DE => [Reg8::E, Reg8::D],
            Reg16::HL => [Reg8::L, Reg8::H],
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SP;

#[derive(Debug, Clone, Copy)]
pub enum Flag {
    /// Carry flag  
    /// Used by conditional jumps and instructions such as ADC, SBC, RL, RLA, etc.  
    /// Is set when:  
    /// - When the result of an 8-bit addition is higher than $FF.
    /// - When the result of a 16-bit addition is higher than $FFFF.
    /// - When the result of a subtraction or comparison is lower than zero (like in Z80 and x86 CPUs, but unlike in 65XX and ARM CPUs).
    /// - When a rotate/shift operation shifts out a “1” bit.
    C = 1 << 4,

    /// Half-carry flag  
    /// These flags are used by the DAA instruction only.  
    /// Indicates carry for the lower 4 bits of the result.  
    H = 1 << 5,

    /// Subtraction flag  
    /// These flags are used by the DAA instruction only.  
    /// Indicates whether the previous instruction has been a subtraction.  
    N = 1 << 6,

    /// Zero flag  
    /// Is set if and only if the result of an operation is zero. Used by conditional jumps.  
    Z = 1 << 7,
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Registers {
    pub pc: u16,
    pub sp: u16,
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    f: u8,
    h: u8,
    l: u8,
}

impl Registers {
    pub fn new(has_bootrom: bool, cartridge_checksum: u8) -> Self {
        let checksum_cmp = if cartridge_checksum == 0 {
            0
        } else {
            Flag::C as u8 | Flag::H as u8
        };
        match has_bootrom {
            true => Registers::default(),
            _ => Registers {
                pc: 0x100,
                sp: 0xFFFE,
                a: 0x01,
                b: 0x00,
                c: 0x13,
                d: 0x00,
                e: 0xD8,
                f: Flag::Z as u8 | checksum_cmp,
                h: 0x01,
                l: 0x4D,
            },
        }
    }

    pub fn read8(&self, reg: Reg8) -> u8 {
        match reg {
            Reg8::A => self.a,
            Reg8::B => self.b,
            Reg8::C => self.c,
            Reg8::D => self.d,
            Reg8::E => self.e,
            Reg8::F => self.f,
            Reg8::H => self.h,
            Reg8::L => self.l,
        }
    }

    pub fn write8(&mut self, reg: Reg8, byte: u8) {
        match reg {
            Reg8::A => self.a = byte,
            Reg8::B => self.b = byte,
            Reg8::C => self.c = byte,
            Reg8::D => self.d = byte,
            Reg8::E => self.e = byte,
            Reg8::F => self.f = byte & 0xF0,
            Reg8::H => self.h = byte,
            Reg8::L => self.l = byte,
        };
    }

    pub fn read16(&self, r16: Reg16) -> u16 {
        let [r8_lo, r8_hi] = Reg16::to_le_r8s(r16);
        let lo = self.read8(r8_lo);
        let hi = self.read8(r8_hi);
        u16::from_le_bytes([lo, hi])
    }

    pub fn write16(&mut self, r16: Reg16, word: u16) {
        let [lo, hi] = u16::to_le_bytes(word);
        let [r8_lo, r8_hi] = Reg16::to_le_r8s(r16);
        self.write8(r8_lo, lo);
        self.write8(r8_hi, hi);
    }

    pub fn get_flag(&self, flag: Flag) -> bool {
        self.f & (flag as u8) != 0
    }

    pub fn set_flag(&mut self, flag: Flag, value: bool) {
        if value {
            self.f |= flag as u8;
        } else {
            self.f &= !(flag as u8);
        }
    }

    pub fn str_r16s(&self) -> String {
        format!(
            "AF: {:04X}, BC: {:04X}, DE: {:04X}, HL: {:04X}",
            self.read16(Reg16::AF),
            self.read16(Reg16::BC),
            self.read16(Reg16::DE),
            self.read16(Reg16::HL)
        )
    }

    pub fn str_pc(&self) -> String {
        format!("PC: {:04X}", self.pc)
    }

    pub fn str_sp(&self) -> String {
        format!("SP: {:04X}", self.sp)
    }

    #[allow(unused)]
    pub fn eq_r16s(&self, other: &Registers) -> bool {
        self.a == other.a
            && self.b == other.b
            && self.c == other.c
            && self.d == other.d
            && self.e == other.e
            && self.f == other.f
            && self.h == other.h
            && self.l == other.l
    }
}

impl Display for Registers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}, {}, {}",
            self.str_pc(),
            self.str_sp(),
            self.str_r16s()
        )
    }
}
