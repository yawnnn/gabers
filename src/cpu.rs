use std::fmt::Debug;

use crate::common::*;
use crate::registers::*;
use crate::stacktrace::*;
use crate::*;

pub enum Condition {
    CF,
    NoCF,
    ZF,
    NoZF,
}

#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Copy)]
pub enum Addr {
    BC,
    DE,
    HL,
    HLI,
    HLD,
    Imm16,
}

#[derive(Clone, Copy)]
pub struct Imm8;

#[derive(Clone, Copy)]
pub struct Imm16;

pub struct Cpu {
    pub regs: Registers,
    pub ime: bool,
    pub low_power_mode: bool,
    pub halt_bug: bool,
    pub pending_ei: u8,
}

impl Cpu {
    pub fn new(has_bootrom: bool, cartridge_checksum: u8) -> Self {
        Cpu {
            regs: Registers::new(has_bootrom, cartridge_checksum),
            ime: false,
            low_power_mode: false,
            halt_bug: false,
            pending_ei: 0,
        }
    }

    pub fn fetch8(&mut self, pe: &mut Peripherals) -> u8 {
        let pc = self.regs.pc;
        self.regs.pc = pc.wrapping_add(1);
        pe.read8(pc)
    }

    pub fn fetch16(&mut self, pe: &mut Peripherals) -> u16 {
        let lo = self.fetch8(pe);
        let hi = self.fetch8(pe);
        u16::from_le_bytes([lo, hi])
    }

    pub fn get_reg8(&self, r8: Reg8) -> u8 {
        self.regs.read8(r8)
    }

    pub fn get_reg16(&self, r16: Reg16) -> u16 {
        self.regs.read16(r16)
    }

    pub fn set_reg8(&mut self, r8: Reg8, value: u8) {
        self.regs.write8(r8, value);
    }

    pub fn set_reg16(&mut self, r16: Reg16, value: u16) {
        self.regs.write16(r16, value);
    }

    pub fn get_flag(&self, flag: Flag) -> bool {
        self.regs.get_flag(flag)
    }

    pub fn set_flag(&mut self, flag: Flag, value: bool) {
        self.regs.set_flag(flag, value);
    }

    pub fn read_addr(&mut self, pe: &mut Peripherals, addr: Addr) -> u16 {
        match addr {
            Addr::BC => self.read16(pe, Reg16::BC),
            Addr::DE => self.read16(pe, Reg16::DE),
            Addr::HL => self.read16(pe, Reg16::HL),
            Addr::HLI => {
                let addr = self.read16(pe, Reg16::HL);
                self.write16(pe, Reg16::HL, addr.wrapping_add(1));
                addr
            }
            Addr::HLD => {
                let addr = self.read16(pe, Reg16::HL);
                self.write16(pe, Reg16::HL, addr.wrapping_sub(1));
                addr
            }
            Addr::Imm16 => self.fetch16(pe),
        }
    }

    fn handle_interrupts(&mut self, pe: &mut Peripherals) -> bool {
        if !self.ime || !pe.inter.has_interrupts() {
            return false;
        }

        self.ime = false;
        pe.tick(); // NOP
        pe.tick(); // NOP
        // manual `call()` instruction, bc the value of IE could change while popping
        self.stack_push(pe, self.regs.pc);
        self.regs.pc = pe.inter.consume();

        true
    }

    pub fn step(&mut self, pe: &mut Peripherals) {
        push_stack_state(self, pe);

        if self.low_power_mode {
            if pe.inter.has_interrupts() {
                self.low_power_mode = false;
            } else {
                pe.tick();
                return;
            }
        }

        // 1. fetch w/out incrementing pc
        let opcode = pe.read8(self.regs.pc);
        // 2. check interrupts and if necessary handle then and stop here
        if self.handle_interrupts(pe) {
            return;
        }
        // 3. otherwise increment pc and proceed
        self.regs.pc = self.regs.pc.wrapping_add(1);

        self.decode_exec(pe, opcode);

        if self.pending_ei > 0 {
            self.pending_ei -= 1;
            if self.pending_ei == 0 {
                self.ime = true;
            }
        }

        if self.halt_bug {
            self.halt_bug = false;
            self.regs.pc = self.regs.pc.wrapping_sub(1);
        }
    }

    // Z N H C
    // * 0 * *
    pub fn alu_add(&mut self, value: u8, cf: bool) -> u8 {
        let a = self.get_reg8(Reg8::A);
        let (res, carry) = a.carrying_add(value, cf);
        let (_, half_carry) = a.half_carrying_add(value, cf);

        self.set_flag(Flag::Z, res == 0);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::H, half_carry);
        self.set_flag(Flag::C, carry);

        res
    }

    // Z N H C
    // * 1 * *
    pub fn alu_sub(&mut self, value: u8, cf: bool) -> u8 {
        let a = self.get_reg8(Reg8::A);
        let (res, carry) = a.borrowing_sub(value, cf);
        let (_, half_carry) = a.half_borrowing_sub(value, cf);

        self.set_flag(Flag::Z, res == 0);
        self.set_flag(Flag::N, true);
        self.set_flag(Flag::H, half_carry);
        self.set_flag(Flag::C, carry);

        res
    }

    // Z N H C
    // - - - *
    pub fn alu_rl(&mut self, value: u8) -> u8 {
        let cf = self.get_flag(Flag::C);
        let res = (value << 1) | cf as u8;
        let new_cf = value & 0x80;

        self.set_flag(Flag::C, new_cf != 0);

        res
    }

    // Z N H C
    // - - - *
    pub fn alu_rlc(&mut self, value: u8) -> u8 {
        let res = value.rotate_left(1);
        let new_cf = value & 0x80;

        self.set_flag(Flag::C, new_cf != 0);

        res
    }

    // Z N H C
    // - - - *
    pub fn alu_rr(&mut self, value: u8) -> u8 {
        let cf = self.get_flag(Flag::C);
        let res = (value >> 1) | ((cf as u8) << 7);
        let new_cf = value & 0x01;

        self.set_flag(Flag::C, new_cf != 0);

        res
    }

    // Z N H C
    // - - - *
    pub fn alu_rrc(&mut self, value: u8) -> u8 {
        let res = value.rotate_right(1);
        let new_cf = value & 0x01;

        self.set_flag(Flag::C, new_cf != 0);

        res
    }

    // Z N H C
    // - - - *
    pub fn alu_sla(&mut self, value: u8) -> u8 {
        let res = value << 1;
        let new_cf = value & 0x80;

        self.set_flag(Flag::C, new_cf != 0);

        res
    }

    // Z N H C
    // - - - *
    pub fn alu_sra(&mut self, value: u8) -> u8 {
        let res = (value >> 1) | (value & 0x80);
        let new_cf = value & 0x01;

        self.set_flag(Flag::C, new_cf != 0);

        res
    }

    // Z N H C
    // - - - *
    pub fn alu_srl(&mut self, value: u8) -> u8 {
        let res = value >> 1;
        let new_cf = value & 0x01;

        self.set_flag(Flag::C, new_cf != 0);

        res
    }

    pub fn stack_push(&mut self, pe: &mut Peripherals, value: u16) {
        let [lo, hi] = u16::to_le_bytes(value);
        pe.tick();
        self.regs.sp = self.regs.sp.wrapping_sub(1);
        pe.write8(self.regs.sp, hi);
        self.regs.sp = self.regs.sp.wrapping_sub(1);
        pe.write8(self.regs.sp, lo);
    }

    pub fn stack_pop(&mut self, pe: &mut Peripherals) -> u16 {
        let lo = pe.read8(self.regs.sp);
        self.regs.sp = self.regs.sp.wrapping_add(1);
        let hi = pe.read8(self.regs.sp);
        self.regs.sp = self.regs.sp.wrapping_add(1);
        u16::from_le_bytes([lo, hi])
    }

    pub fn check_condition(&self, cond: Condition) -> bool {
        match cond {
            Condition::CF => self.get_flag(Flag::C),
            Condition::NoCF => !self.get_flag(Flag::C),
            Condition::ZF => self.get_flag(Flag::Z),
            Condition::NoZF => !self.get_flag(Flag::Z),
        }
    }

    pub fn jump_rel(&mut self, pe: &mut Peripherals, offset: i8) {
        self.regs.pc = self.regs.pc.wrapping_add_signed(offset as i16);
        pe.tick();
    }

    pub fn jump_abs(&mut self, pe: &mut Peripherals, addr: u16) {
        self.regs.pc = addr;
        pe.tick();
    }

    pub fn call(&mut self, pe: &mut Peripherals, addr: u16) {
        self.stack_push(pe, self.regs.pc);
        self.regs.pc = addr; // no step (jump_abs)
    }
}

pub trait In8<T> {
    fn read8(&mut self, pe: &mut Peripherals, src: T) -> u8;
}

pub trait Out8<T> {
    fn write8(&mut self, pe: &mut Peripherals, dst: T, value: u8);
}

pub trait In16<T> {
    fn read16(&mut self, pe: &mut Peripherals, src: T) -> u16;
}

pub trait Out16<T> {
    fn write16(&mut self, pe: &mut Peripherals, dst: T, value: u16);
}

impl In8<Reg8> for Cpu {
    fn read8(&mut self, _: &mut Peripherals, src: Reg8) -> u8 {
        self.get_reg8(src)
    }
}

impl Out8<Reg8> for Cpu {
    fn write8(&mut self, _: &mut Peripherals, dst: Reg8, value: u8) {
        self.set_reg8(dst, value);
    }
}

impl In16<Reg16> for Cpu {
    fn read16(&mut self, _: &mut Peripherals, src: Reg16) -> u16 {
        self.get_reg16(src)
    }
}

impl Out16<Reg16> for Cpu {
    fn write16(&mut self, _: &mut Peripherals, dst: Reg16, value: u16) {
        self.set_reg16(dst, value);
    }
}

impl In8<Addr> for Cpu {
    fn read8(&mut self, pe: &mut Peripherals, src: Addr) -> u8 {
        let addr = self.read_addr(pe, src);
        pe.read8(addr)
    }
}

impl Out8<Addr> for Cpu {
    fn write8(&mut self, pe: &mut Peripherals, dst: Addr, value: u8) {
        let addr = self.read_addr(pe, dst);
        pe.write8(addr, value)
    }
}

impl In16<SP> for Cpu {
    fn read16(&mut self, _: &mut Peripherals, _: SP) -> u16 {
        self.regs.sp
    }
}

impl Out16<SP> for Cpu {
    fn write16(&mut self, _: &mut Peripherals, _: SP, value: u16) {
        self.regs.sp = value;
    }
}

impl In8<Imm8> for Cpu {
    fn read8(&mut self, pe: &mut Peripherals, _: Imm8) -> u8 {
        self.fetch8(pe)
    }
}

impl In16<Imm16> for Cpu {
    fn read16(&mut self, pe: &mut Peripherals, _: Imm16) -> u16 {
        self.fetch16(pe)
    }
}

pub trait Io8<T>: In8<T> + Out8<T> {}

impl<T> Io8<T> for Cpu where Cpu: In8<T> + Out8<T> {}

pub trait Io16<T>: In16<T> + Out16<T> {}

impl<T> Io16<T> for Cpu where Cpu: In16<T> + Out16<T> {}
