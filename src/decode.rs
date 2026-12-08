use crate::cpu::*;
use crate::registers::{Reg8::*, Reg16::*, SP};
use crate::*;

impl Cpu {
    pub fn decode_exec(&mut self, pe: &mut Peripherals, opcode: u8) {
        match opcode {
            // --- 8-bit operations
            // 8-bit loads
            0x7F => self.load8(pe, A, A),
            0x78 => self.load8(pe, A, B),
            0x79 => self.load8(pe, A, C),
            0x7A => self.load8(pe, A, D),
            0x7B => self.load8(pe, A, E),
            0x7C => self.load8(pe, A, H),
            0x7D => self.load8(pe, A, L),
            0x7E => self.load8(pe, A, Addr::HL),
            0x47 => self.load8(pe, B, A),
            0x40 => self.load8_b_b(pe),
            0x41 => self.load8(pe, B, C),
            0x42 => self.load8(pe, B, D),
            0x43 => self.load8(pe, B, E),
            0x44 => self.load8(pe, B, H),
            0x45 => self.load8(pe, B, L),
            0x46 => self.load8(pe, B, Addr::HL),
            0x4F => self.load8(pe, C, A),
            0x48 => self.load8(pe, C, B),
            0x49 => self.load8(pe, C, C),
            0x4A => self.load8(pe, C, D),
            0x4B => self.load8(pe, C, E),
            0x4C => self.load8(pe, C, H),
            0x4D => self.load8(pe, C, L),
            0x4E => self.load8(pe, C, Addr::HL),
            0x57 => self.load8(pe, D, A),
            0x50 => self.load8(pe, D, B),
            0x51 => self.load8(pe, D, C),
            0x52 => self.load8_d_d(pe),
            0x53 => self.load8(pe, D, E),
            0x54 => self.load8(pe, D, H),
            0x55 => self.load8(pe, D, L),
            0x56 => self.load8(pe, D, Addr::HL),
            0x5F => self.load8(pe, E, A),
            0x58 => self.load8(pe, E, B),
            0x59 => self.load8(pe, E, C),
            0x5A => self.load8(pe, E, D),
            0x5B => self.load8(pe, E, E),
            0x5C => self.load8(pe, E, H),
            0x5D => self.load8(pe, E, L),
            0x5E => self.load8(pe, E, Addr::HL),
            0x67 => self.load8(pe, H, A),
            0x60 => self.load8(pe, H, B),
            0x61 => self.load8(pe, H, C),
            0x62 => self.load8(pe, H, D),
            0x63 => self.load8(pe, H, E),
            0x64 => self.load8(pe, H, H),
            0x65 => self.load8(pe, H, L),
            0x66 => self.load8(pe, H, Addr::HL),
            0x6F => self.load8(pe, L, A),
            0x68 => self.load8(pe, L, B),
            0x69 => self.load8(pe, L, C),
            0x6A => self.load8(pe, L, D),
            0x6B => self.load8(pe, L, E),
            0x6C => self.load8(pe, L, H),
            0x6D => self.load8(pe, L, L),
            0x6E => self.load8(pe, L, Addr::HL),
            0x3E => self.load8(pe, A, Imm8),
            0x06 => self.load8(pe, B, Imm8),
            0x0E => self.load8(pe, C, Imm8),
            0x16 => self.load8(pe, D, Imm8),
            0x1E => self.load8(pe, E, Imm8),
            0x26 => self.load8(pe, H, Imm8),
            0x2E => self.load8(pe, L, Imm8),
            0x36 => self.load8(pe, Addr::HL, Imm8),
            0x77 => self.load8(pe, Addr::HL, A),
            0x70 => self.load8(pe, Addr::HL, B),
            0x71 => self.load8(pe, Addr::HL, C),
            0x72 => self.load8(pe, Addr::HL, D),
            0x73 => self.load8(pe, Addr::HL, E),
            0x74 => self.load8(pe, Addr::HL, H),
            0x75 => self.load8(pe, Addr::HL, L),
            0x0A => self.load8(pe, A, Addr::BC),
            0x02 => self.load8(pe, Addr::BC, A),
            0x1A => self.load8(pe, A, Addr::DE),
            0x12 => self.load8(pe, Addr::DE, A),
            0xFA => self.load8(pe, A, Addr::Imm16),
            0xEA => self.load8(pe, Addr::Imm16, A),
            0x3A => self.load8(pe, A, Addr::HLD),
            0x32 => self.load8(pe, Addr::HLD, A),
            0x2A => self.load8(pe, A, Addr::HLI),
            0x22 => self.load8(pe, Addr::HLI, A),
            0xF2 => self.ldh8_addr_a(pe, C),
            0xE2 => self.ldh8_a_addr(pe, C),
            0xF0 => self.ldh8_addr_a(pe, Imm8),
            0xE0 => self.ldh8_a_addr(pe, Imm8),
            // 8-bit arithmetic
            0x87 => self.add8(pe, A),
            0x80 => self.add8(pe, B),
            0x81 => self.add8(pe, C),
            0x82 => self.add8(pe, D),
            0x83 => self.add8(pe, E),
            0x84 => self.add8(pe, H),
            0x85 => self.add8(pe, L),
            0x86 => self.add8(pe, Addr::HL),
            0xC6 => self.add8(pe, Imm8),
            0x8F => self.adc8(pe, A),
            0x88 => self.adc8(pe, B),
            0x89 => self.adc8(pe, C),
            0x8A => self.adc8(pe, D),
            0x8B => self.adc8(pe, E),
            0x8C => self.adc8(pe, H),
            0x8D => self.adc8(pe, L),
            0x8E => self.adc8(pe, Addr::HL),
            0xCE => self.adc8(pe, Imm8),
            0x97 => self.sub8(pe, A),
            0x90 => self.sub8(pe, B),
            0x91 => self.sub8(pe, C),
            0x92 => self.sub8(pe, D),
            0x93 => self.sub8(pe, E),
            0x94 => self.sub8(pe, H),
            0x95 => self.sub8(pe, L),
            0x96 => self.sub8(pe, Addr::HL),
            0xD6 => self.sub8(pe, Imm8),
            0x9F => self.sbc8(pe, A),
            0x98 => self.sbc8(pe, B),
            0x99 => self.sbc8(pe, C),
            0x9A => self.sbc8(pe, D),
            0x9B => self.sbc8(pe, E),
            0x9C => self.sbc8(pe, H),
            0x9D => self.sbc8(pe, L),
            0x9E => self.sbc8(pe, Addr::HL),
            0xDE => self.sbc8(pe, Imm8),
            0xBF => self.cmp8(pe, A),
            0xB8 => self.cmp8(pe, B),
            0xB9 => self.cmp8(pe, C),
            0xBA => self.cmp8(pe, D),
            0xBB => self.cmp8(pe, E),
            0xBC => self.cmp8(pe, H),
            0xBD => self.cmp8(pe, L),
            0xBE => self.cmp8(pe, Addr::HL),
            0xFE => self.cmp8(pe, Imm8),
            0xA7 => self.and8(pe, A),
            0xA0 => self.and8(pe, B),
            0xA1 => self.and8(pe, C),
            0xA2 => self.and8(pe, D),
            0xA3 => self.and8(pe, E),
            0xA4 => self.and8(pe, H),
            0xA5 => self.and8(pe, L),
            0xA6 => self.and8(pe, Addr::HL),
            0xE6 => self.and8(pe, Imm8),
            0xB7 => self.or8(pe, A),
            0xB0 => self.or8(pe, B),
            0xB1 => self.or8(pe, C),
            0xB2 => self.or8(pe, D),
            0xB3 => self.or8(pe, E),
            0xB4 => self.or8(pe, H),
            0xB5 => self.or8(pe, L),
            0xB6 => self.or8(pe, Addr::HL),
            0xF6 => self.or8(pe, Imm8),
            0xAF => self.xor8(pe, A),
            0xA8 => self.xor8(pe, B),
            0xA9 => self.xor8(pe, C),
            0xAA => self.xor8(pe, D),
            0xAB => self.xor8(pe, E),
            0xAC => self.xor8(pe, H),
            0xAD => self.xor8(pe, L),
            0xAE => self.xor8(pe, Addr::HL),
            0xEE => self.xor8(pe, Imm8),
            0x3C => self.inc8(pe, A),
            0x04 => self.inc8(pe, B),
            0x0C => self.inc8(pe, C),
            0x14 => self.inc8(pe, D),
            0x1C => self.inc8(pe, E),
            0x24 => self.inc8(pe, H),
            0x2C => self.inc8(pe, L),
            0x34 => self.inc8(pe, Addr::HL),
            0x3D => self.dec8(pe, A),
            0x05 => self.dec8(pe, B),
            0x0D => self.dec8(pe, C),
            0x15 => self.dec8(pe, D),
            0x1D => self.dec8(pe, E),
            0x25 => self.dec8(pe, H),
            0x2D => self.dec8(pe, L),
            0x35 => self.dec8(pe, Addr::HL),
            0x07 => self.rlca(pe),
            0x17 => self.rla(pe),
            0x0F => self.rrca(pe),
            0x1F => self.rra(pe),
            // --- Control
            0xC3 => self.jump16(pe, Imm16),
            0xE9 => self.jump16_hl(pe),
            0x18 => self.jumpr8(pe),
            0xCD => self.call16(pe),
            0xC9 => self.ret(pe),
            0xD9 => self.reti(pe),
            0xC7 => self.rst(pe, 0x00),
            0xCF => self.rst(pe, 0x08),
            0xD7 => self.rst(pe, 0x10),
            0xDF => self.rst(pe, 0x18),
            0xE7 => self.rst(pe, 0x20),
            0xEF => self.rst(pe, 0x28),
            0xF7 => self.rst(pe, 0x30),
            0xFF => self.rst(pe, 0x38),
            // --- Conditional jumps/calls/returns
            0xC2 => self.jump16_cc(pe, Condition::NoZF),
            0xCA => self.jump16_cc(pe, Condition::ZF),
            0xD2 => self.jump16_cc(pe, Condition::NoCF),
            0xDA => self.jump16_cc(pe, Condition::CF),
            0x20 => self.jumpr8_cc(pe, Condition::NoZF),
            0x28 => self.jumpr8_cc(pe, Condition::ZF),
            0x30 => self.jumpr8_cc(pe, Condition::NoCF),
            0x38 => self.jumpr8_cc(pe, Condition::CF),
            0xC4 => self.call16_cc(pe, Condition::NoZF),
            0xCC => self.call16_cc(pe, Condition::ZF),
            0xD4 => self.call16_cc(pe, Condition::NoCF),
            0xDC => self.call16_cc(pe, Condition::CF),
            0xC0 => self.ret_cc(pe, Condition::NoZF),
            0xC8 => self.ret_cc(pe, Condition::ZF),
            0xD0 => self.ret_cc(pe, Condition::NoCF),
            0xD8 => self.ret_cc(pe, Condition::CF),
            // --- Miscellaneous
            0x76 => self.halt(pe),
            0x10 => self.stop(pe),
            0xF3 => self.di(pe),
            0xFB => self.ei(pe),
            0x3F => self.ccf(pe),
            0x37 => self.scf(pe),
            0x00 => self.nop(),
            0x27 => self.daa(pe),
            0x2F => self.cpl(pe),
            // --- 16-bit operations
            // 16-bit loads
            0x01 => self.load16(pe, BC, Imm16),
            0x11 => self.load16(pe, DE, Imm16),
            0x21 => self.load16(pe, HL, Imm16),
            0x31 => self.load16(pe, SP, Imm16),
            0x08 => self.load16_imm_sp(pe),
            0xF9 => self.load16_sp_hl(pe),
            0xF8 => self.load16_hl_sp_e8(pe),
            0xC5 => self.push16(pe, BC),
            0xD5 => self.push16(pe, DE),
            0xE5 => self.push16(pe, HL),
            0xF5 => self.push16(pe, AF),
            0xC1 => self.pop16(pe, BC),
            0xD1 => self.pop16(pe, DE),
            0xE1 => self.pop16(pe, HL),
            0xF1 => self.pop16(pe, AF),
            // 16-bit arithmetic
            0x09 => self.add16_hl(pe, BC),
            0x19 => self.add16_hl(pe, DE),
            0x29 => self.add16_hl(pe, HL),
            0x39 => self.add16_hl(pe, SP),
            0xE8 => self.add16_sp_e(pe),
            0x03 => self.inc16(pe, BC),
            0x13 => self.inc16(pe, DE),
            0x23 => self.inc16(pe, HL),
            0x33 => self.inc16(pe, SP),
            0x0B => self.dec16(pe, BC),
            0x1B => self.dec16(pe, DE),
            0x2B => self.dec16(pe, HL),
            0x3B => self.dec16(pe, SP),
            0xCB => {
                let opcode = self.fetch8(pe);
                self.decode_exec_cb(pe, opcode)
            }
            0xD3 | 0xDB | 0xDD | 0xE3 | 0xE4 | 0xEB | 0xEC | 0xED | 0xF4 | 0xFC | 0xFD => {
                panic!("Unexpected instruction");
            }
        }
    }

    fn decode_exec_cb(&mut self, pe: &mut Peripherals, opcode: u8) {
        match opcode {
            // --- 8-bit operations
            // 8-bit arithmetic
            0x07 => self.rlc8(pe, A),
            0x00 => self.rlc8(pe, B),
            0x01 => self.rlc8(pe, C),
            0x02 => self.rlc8(pe, D),
            0x03 => self.rlc8(pe, E),
            0x04 => self.rlc8(pe, H),
            0x05 => self.rlc8(pe, L),
            0x06 => self.rlc8(pe, Addr::HL),
            0x17 => self.rl8(pe, A),
            0x10 => self.rl8(pe, B),
            0x11 => self.rl8(pe, C),
            0x12 => self.rl8(pe, D),
            0x13 => self.rl8(pe, E),
            0x14 => self.rl8(pe, H),
            0x15 => self.rl8(pe, L),
            0x16 => self.rl8(pe, Addr::HL),
            0x0F => self.rrc8(pe, A),
            0x08 => self.rrc8(pe, B),
            0x09 => self.rrc8(pe, C),
            0x0A => self.rrc8(pe, D),
            0x0B => self.rrc8(pe, E),
            0x0C => self.rrc8(pe, H),
            0x0D => self.rrc8(pe, L),
            0x0E => self.rrc8(pe, Addr::HL),
            0x1F => self.rr8(pe, A),
            0x18 => self.rr8(pe, B),
            0x19 => self.rr8(pe, C),
            0x1A => self.rr8(pe, D),
            0x1B => self.rr8(pe, E),
            0x1C => self.rr8(pe, H),
            0x1D => self.rr8(pe, L),
            0x1E => self.rr8(pe, Addr::HL),
            0x27 => self.sla8(pe, A),
            0x20 => self.sla8(pe, B),
            0x21 => self.sla8(pe, C),
            0x22 => self.sla8(pe, D),
            0x23 => self.sla8(pe, E),
            0x24 => self.sla8(pe, H),
            0x25 => self.sla8(pe, L),
            0x26 => self.sla8(pe, Addr::HL),
            0x2F => self.sra8(pe, A),
            0x28 => self.sra8(pe, B),
            0x29 => self.sra8(pe, C),
            0x2A => self.sra8(pe, D),
            0x2B => self.sra8(pe, E),
            0x2C => self.sra8(pe, H),
            0x2D => self.sra8(pe, L),
            0x2E => self.sra8(pe, Addr::HL),
            0x3F => self.srl8(pe, A),
            0x38 => self.srl8(pe, B),
            0x39 => self.srl8(pe, C),
            0x3A => self.srl8(pe, D),
            0x3B => self.srl8(pe, E),
            0x3C => self.srl8(pe, H),
            0x3D => self.srl8(pe, L),
            0x3E => self.srl8(pe, Addr::HL),
            0x37 => self.swap8(pe, A),
            0x30 => self.swap8(pe, B),
            0x31 => self.swap8(pe, C),
            0x32 => self.swap8(pe, D),
            0x33 => self.swap8(pe, E),
            0x34 => self.swap8(pe, H),
            0x35 => self.swap8(pe, L),
            0x36 => self.swap8(pe, Addr::HL),
            0x47 => self.bit8(pe, 0, A),
            0x4F => self.bit8(pe, 1, A),
            0x57 => self.bit8(pe, 2, A),
            0x5F => self.bit8(pe, 3, A),
            0x67 => self.bit8(pe, 4, A),
            0x6F => self.bit8(pe, 5, A),
            0x77 => self.bit8(pe, 6, A),
            0x7F => self.bit8(pe, 7, A),
            0x40 => self.bit8(pe, 0, B),
            0x48 => self.bit8(pe, 1, B),
            0x50 => self.bit8(pe, 2, B),
            0x58 => self.bit8(pe, 3, B),
            0x60 => self.bit8(pe, 4, B),
            0x68 => self.bit8(pe, 5, B),
            0x70 => self.bit8(pe, 6, B),
            0x78 => self.bit8(pe, 7, B),
            0x41 => self.bit8(pe, 0, C),
            0x49 => self.bit8(pe, 1, C),
            0x51 => self.bit8(pe, 2, C),
            0x59 => self.bit8(pe, 3, C),
            0x61 => self.bit8(pe, 4, C),
            0x69 => self.bit8(pe, 5, C),
            0x71 => self.bit8(pe, 6, C),
            0x79 => self.bit8(pe, 7, C),
            0x42 => self.bit8(pe, 0, D),
            0x4A => self.bit8(pe, 1, D),
            0x52 => self.bit8(pe, 2, D),
            0x5A => self.bit8(pe, 3, D),
            0x62 => self.bit8(pe, 4, D),
            0x6A => self.bit8(pe, 5, D),
            0x72 => self.bit8(pe, 6, D),
            0x7A => self.bit8(pe, 7, D),
            0x43 => self.bit8(pe, 0, E),
            0x4B => self.bit8(pe, 1, E),
            0x53 => self.bit8(pe, 2, E),
            0x5B => self.bit8(pe, 3, E),
            0x63 => self.bit8(pe, 4, E),
            0x6B => self.bit8(pe, 5, E),
            0x73 => self.bit8(pe, 6, E),
            0x7B => self.bit8(pe, 7, E),
            0x44 => self.bit8(pe, 0, H),
            0x4C => self.bit8(pe, 1, H),
            0x54 => self.bit8(pe, 2, H),
            0x5C => self.bit8(pe, 3, H),
            0x64 => self.bit8(pe, 4, H),
            0x6C => self.bit8(pe, 5, H),
            0x74 => self.bit8(pe, 6, H),
            0x7C => self.bit8(pe, 7, H),
            0x45 => self.bit8(pe, 0, L),
            0x4D => self.bit8(pe, 1, L),
            0x55 => self.bit8(pe, 2, L),
            0x5D => self.bit8(pe, 3, L),
            0x65 => self.bit8(pe, 4, L),
            0x6D => self.bit8(pe, 5, L),
            0x75 => self.bit8(pe, 6, L),
            0x7D => self.bit8(pe, 7, L),
            0x46 => self.bit8(pe, 0, Addr::HL),
            0x4E => self.bit8(pe, 1, Addr::HL),
            0x56 => self.bit8(pe, 2, Addr::HL),
            0x5E => self.bit8(pe, 3, Addr::HL),
            0x66 => self.bit8(pe, 4, Addr::HL),
            0x6E => self.bit8(pe, 5, Addr::HL),
            0x76 => self.bit8(pe, 6, Addr::HL),
            0x7E => self.bit8(pe, 7, Addr::HL),
            0xC7 => self.set8(pe, 0, A),
            0xCF => self.set8(pe, 1, A),
            0xD7 => self.set8(pe, 2, A),
            0xDF => self.set8(pe, 3, A),
            0xE7 => self.set8(pe, 4, A),
            0xEF => self.set8(pe, 5, A),
            0xF7 => self.set8(pe, 6, A),
            0xFF => self.set8(pe, 7, A),
            0xC0 => self.set8(pe, 0, B),
            0xC8 => self.set8(pe, 1, B),
            0xD0 => self.set8(pe, 2, B),
            0xD8 => self.set8(pe, 3, B),
            0xE0 => self.set8(pe, 4, B),
            0xE8 => self.set8(pe, 5, B),
            0xF0 => self.set8(pe, 6, B),
            0xF8 => self.set8(pe, 7, B),
            0xC1 => self.set8(pe, 0, C),
            0xC9 => self.set8(pe, 1, C),
            0xD1 => self.set8(pe, 2, C),
            0xD9 => self.set8(pe, 3, C),
            0xE1 => self.set8(pe, 4, C),
            0xE9 => self.set8(pe, 5, C),
            0xF1 => self.set8(pe, 6, C),
            0xF9 => self.set8(pe, 7, C),
            0xC2 => self.set8(pe, 0, D),
            0xCA => self.set8(pe, 1, D),
            0xD2 => self.set8(pe, 2, D),
            0xDA => self.set8(pe, 3, D),
            0xE2 => self.set8(pe, 4, D),
            0xEA => self.set8(pe, 5, D),
            0xF2 => self.set8(pe, 6, D),
            0xFA => self.set8(pe, 7, D),
            0xC3 => self.set8(pe, 0, E),
            0xCB => self.set8(pe, 1, E),
            0xD3 => self.set8(pe, 2, E),
            0xDB => self.set8(pe, 3, E),
            0xE3 => self.set8(pe, 4, E),
            0xEB => self.set8(pe, 5, E),
            0xF3 => self.set8(pe, 6, E),
            0xFB => self.set8(pe, 7, E),
            0xC4 => self.set8(pe, 0, H),
            0xCC => self.set8(pe, 1, H),
            0xD4 => self.set8(pe, 2, H),
            0xDC => self.set8(pe, 3, H),
            0xE4 => self.set8(pe, 4, H),
            0xEC => self.set8(pe, 5, H),
            0xF4 => self.set8(pe, 6, H),
            0xFC => self.set8(pe, 7, H),
            0xC5 => self.set8(pe, 0, L),
            0xCD => self.set8(pe, 1, L),
            0xD5 => self.set8(pe, 2, L),
            0xDD => self.set8(pe, 3, L),
            0xE5 => self.set8(pe, 4, L),
            0xED => self.set8(pe, 5, L),
            0xF5 => self.set8(pe, 6, L),
            0xFD => self.set8(pe, 7, L),
            0xC6 => self.set8(pe, 0, Addr::HL),
            0xCE => self.set8(pe, 1, Addr::HL),
            0xD6 => self.set8(pe, 2, Addr::HL),
            0xDE => self.set8(pe, 3, Addr::HL),
            0xE6 => self.set8(pe, 4, Addr::HL),
            0xEE => self.set8(pe, 5, Addr::HL),
            0xF6 => self.set8(pe, 6, Addr::HL),
            0xFE => self.set8(pe, 7, Addr::HL),
            0x87 => self.res8(pe, 0, A),
            0x8F => self.res8(pe, 1, A),
            0x97 => self.res8(pe, 2, A),
            0x9F => self.res8(pe, 3, A),
            0xA7 => self.res8(pe, 4, A),
            0xAF => self.res8(pe, 5, A),
            0xB7 => self.res8(pe, 6, A),
            0xBF => self.res8(pe, 7, A),
            0x80 => self.res8(pe, 0, B),
            0x88 => self.res8(pe, 1, B),
            0x90 => self.res8(pe, 2, B),
            0x98 => self.res8(pe, 3, B),
            0xA0 => self.res8(pe, 4, B),
            0xA8 => self.res8(pe, 5, B),
            0xB0 => self.res8(pe, 6, B),
            0xB8 => self.res8(pe, 7, B),
            0x81 => self.res8(pe, 0, C),
            0x89 => self.res8(pe, 1, C),
            0x91 => self.res8(pe, 2, C),
            0x99 => self.res8(pe, 3, C),
            0xA1 => self.res8(pe, 4, C),
            0xA9 => self.res8(pe, 5, C),
            0xB1 => self.res8(pe, 6, C),
            0xB9 => self.res8(pe, 7, C),
            0x82 => self.res8(pe, 0, D),
            0x8A => self.res8(pe, 1, D),
            0x92 => self.res8(pe, 2, D),
            0x9A => self.res8(pe, 3, D),
            0xA2 => self.res8(pe, 4, D),
            0xAA => self.res8(pe, 5, D),
            0xB2 => self.res8(pe, 6, D),
            0xBA => self.res8(pe, 7, D),
            0x83 => self.res8(pe, 0, E),
            0x8B => self.res8(pe, 1, E),
            0x93 => self.res8(pe, 2, E),
            0x9B => self.res8(pe, 3, E),
            0xA3 => self.res8(pe, 4, E),
            0xAB => self.res8(pe, 5, E),
            0xB3 => self.res8(pe, 6, E),
            0xBB => self.res8(pe, 7, E),
            0x84 => self.res8(pe, 0, H),
            0x8C => self.res8(pe, 1, H),
            0x94 => self.res8(pe, 2, H),
            0x9C => self.res8(pe, 3, H),
            0xA4 => self.res8(pe, 4, H),
            0xAC => self.res8(pe, 5, H),
            0xB4 => self.res8(pe, 6, H),
            0xBC => self.res8(pe, 7, H),
            0x85 => self.res8(pe, 0, L),
            0x8D => self.res8(pe, 1, L),
            0x95 => self.res8(pe, 2, L),
            0x9D => self.res8(pe, 3, L),
            0xA5 => self.res8(pe, 4, L),
            0xAD => self.res8(pe, 5, L),
            0xB5 => self.res8(pe, 6, L),
            0xBD => self.res8(pe, 7, L),
            0x86 => self.res8(pe, 0, Addr::HL),
            0x8E => self.res8(pe, 1, Addr::HL),
            0x96 => self.res8(pe, 2, Addr::HL),
            0x9E => self.res8(pe, 3, Addr::HL),
            0xA6 => self.res8(pe, 4, Addr::HL),
            0xAE => self.res8(pe, 5, Addr::HL),
            0xB6 => self.res8(pe, 6, Addr::HL),
            0xBE => self.res8(pe, 7, Addr::HL),
        }
    }
}

// #[cfg(test)]
// mod tests {
//     use super::*;

//     //  0  1  2  3  4  5  6  7  8  9  a  b  c  d  e  f
//     const OP_CYCLES: [MCycle; 256] = [
//         1, 3, 2, 2, 1, 1, 2, 1, 5, 2, 2, 2, 1, 1, 2, 1, // 0
//         1, 3, 2, 2, 1, 1, 2, 1, 3, 2, 2, 2, 1, 1, 2, 1, // 1
//         2, 3, 2, 2, 1, 1, 2, 1, 2, 2, 2, 2, 1, 1, 2, 1, // 2
//         2, 3, 2, 2, 3, 3, 3, 1, 2, 2, 2, 2, 1, 1, 2, 1, // 3
//         1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 2, 1, // 4
//         1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 2, 1, // 5
//         1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 2, 1, // 6
//         2, 2, 2, 2, 2, 2, 1, 2, 1, 1, 1, 1, 1, 1, 2, 1, // 7
//         1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 2, 1, // 8
//         1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 2, 1, // 9
//         1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 2, 1, // a
//         1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 2, 1, // b
//         2, 3, 3, 4, 3, 4, 2, 4, 2, 4, 3, 0, 3, 6, 2, 4, // c
//         2, 3, 3, 0, 3, 4, 2, 4, 2, 4, 3, 0, 3, 0, 2, 4, // d
//         3, 3, 2, 0, 0, 4, 2, 4, 4, 1, 4, 0, 0, 0, 2, 4, // e
//         3, 3, 2, 1, 0, 4, 2, 4, 3, 2, 4, 1, 0, 0, 2, 4, // f
//     ];

//     //  0  1  2  3  4  5  6  7  8  9  a  b  c  d  e  f
//     const CB_CYCLES: [MCycle; 256] = [
//         2, 2, 2, 2, 2, 2, 4, 2, 2, 2, 2, 2, 2, 2, 4, 2, // 0
//         2, 2, 2, 2, 2, 2, 4, 2, 2, 2, 2, 2, 2, 2, 4, 2, // 1
//         2, 2, 2, 2, 2, 2, 4, 2, 2, 2, 2, 2, 2, 2, 4, 2, // 2
//         2, 2, 2, 2, 2, 2, 4, 2, 2, 2, 2, 2, 2, 2, 4, 2, // 3
//         2, 2, 2, 2, 2, 2, 3, 2, 2, 2, 2, 2, 2, 2, 3, 2, // 4
//         2, 2, 2, 2, 2, 2, 3, 2, 2, 2, 2, 2, 2, 2, 3, 2, // 5
//         2, 2, 2, 2, 2, 2, 3, 2, 2, 2, 2, 2, 2, 2, 3, 2, // 6
//         2, 2, 2, 2, 2, 2, 3, 2, 2, 2, 2, 2, 2, 2, 3, 2, // 7
//         2, 2, 2, 2, 2, 2, 4, 2, 2, 2, 2, 2, 2, 2, 4, 2, // 8
//         2, 2, 2, 2, 2, 2, 4, 2, 2, 2, 2, 2, 2, 2, 4, 2, // 9
//         2, 2, 2, 2, 2, 2, 4, 2, 2, 2, 2, 2, 2, 2, 4, 2, // a
//         2, 2, 2, 2, 2, 2, 4, 2, 2, 2, 2, 2, 2, 2, 4, 2, // b
//         2, 2, 2, 2, 2, 2, 4, 2, 2, 2, 2, 2, 2, 2, 4, 2, // c
//         2, 2, 2, 2, 2, 2, 4, 2, 2, 2, 2, 2, 2, 2, 4, 2, // d
//         2, 2, 2, 2, 2, 2, 4, 2, 2, 2, 2, 2, 2, 2, 4, 2, // e
//         2, 2, 2, 2, 2, 2, 4, 2, 2, 2, 2, 2, 2, 2, 4, 2, // f
//     ];

//     pub fn empty_peripherals_and_cpu() -> (Peripherals, Cpu) {
//         let rom_path = "/home/yawn/code/gabers/mooneye-test-suite/build/acceptance/add_sp_e_timing.gb";
//         new_peripherals_and_cpu(rom_path, None, Rc::new(RefCell::new(NoSerialCableIo)), true)
//     }

//     #[test]
//     fn test_decode() {
//         let (mut pe, mut cpu) = empty_peripherals_and_cpu();
//         let cc_1 = [0xC2, 0xCA, 0xD2, 0xDA, 0x20, 0x28, 0x30, 0x38];
//         let cc_3 = [0xC4, 0xCC, 0xD4, 0xDC, 0xC0, 0xC8, 0xD0, 0xD8];
//         let zeros = [
//             0xD3, 0xDB, 0xDD, 0xE3, 0xE4, 0xEB, 0xEC, 0xED, 0xF4, 0xFC, 0xFD, 0xCB,
//         ];
//         for (opcode, cycles) in OP_CYCLES.into_iter().enumerate() {
//             if zeros.contains(&opcode) {
//                 continue;
//             }
//             let mut reps = 1;
//             let mut delta = [0, 0];
//             if cc_1.contains(&opcode) {
//                 reps = 2;
//                 delta[1] = 1;
//             } else if cc_3.contains(&opcode) {
//                 reps = 2;
//                 delta[1] = 3;
//             }
//             for dt in delta.into_iter().take(reps) {
//                 cpu.regs.pc = *wram_range!().start() as u16;
//                 pe.wram.write8(cpu.regs.pc, opcode as u8);
//                 cpu.check_condition_result = Some(dt != 0);
//                 pe.steps_count = 0;
//                 cpu.fetch_exec(&mut pe);
//                 assert_eq!(
//                     pe.steps_count,
//                     cycles as usize + dt,
//                     "opcode: 0x{opcode:02X} -> {}",
//                     get_src_decode(opcode as u8, false).unwrap()
//                 );
//             }
//         }
//         for (opcode, cycles) in CB_CYCLES.into_iter().enumerate() {
//             cpu.regs.pc = *wram_range!().start() as u16;
//             pe.wram.write8(cpu.regs.pc, 0xCB);
//             pe.wram.write8(cpu.regs.pc + 1, opcode as u8);
//             pe.steps_count = 0;
//             cpu.fetch_exec(&mut pe);
//             assert_eq!(
//                 pe.steps_count,
//                 cycles as usize,
//                 "opcode: 0xCB 0x{opcode:02X} -> {}",
//                 get_src_decode(opcode as u8, true).unwrap()
//             );
//         }
//     }
// }
