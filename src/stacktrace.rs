#![allow(unused)]

use std::collections::BTreeMap;
use std::fmt::{Debug, Display};
use std::fs;

use crate::registers::*;
use crate::*;

#[derive(Default, Clone)]
pub struct StackState {
    regs: Registers,
    timer: Timer,
    ppu: String,
    inter: Interrupts,
    ime: bool,
    fetch0: u8,
    fetch1: u8,
    fetch2: u8,
    repeats: usize,
    count: usize,
}

// yeah, i'm doing this...
pub fn get_src_decode(opcode: u8, is_cb: bool) -> Option<String> {
    const DECODE_SRC: &str = include_str!("decode.rs");
    const FN_MARKER: &str = " fn ";

    let (_, rest) = DECODE_SRC.split_once(FN_MARKER)?;
    let (src_nocb, src_cb) = rest.split_once(FN_MARKER)?;
    let src = if is_cb { src_cb } else { src_nocb };
    let (_, rest) = src.split_once(&format!("{opcode:02X} => self."))?;
    let (desc, _) = rest.split_once('\n')?;
    let desc = desc.trim().strip_suffix(",")?;
    let (name, rest) = desc.split_once('(')?;
    let params = rest
        .strip_prefix("pe, ")
        .or(rest.strip_prefix("pe"))
        .unwrap_or(rest);
    Some(format!("{name}({params}"))
}

impl StackState {
    fn new(cpu: &Cpu, pe: &Peripherals, count: usize) -> Self {
        StackState {
            regs: cpu.regs,
            timer: pe.timer,
            inter: pe.inter,
            ppu: pe.ppu.to_string(),
            ime: cpu.ime,
            fetch0: pe.read8_unchecked(cpu.regs.pc),
            fetch1: pe.read8_unchecked(cpu.regs.pc.wrapping_add(1)),
            fetch2: pe.read8_unchecked(cpu.regs.pc.wrapping_add(2)),
            repeats: 1,
            count,
        }
    }

    /// return the instruction description + the first 1 byte following it
    fn str_instruction(&self) -> String {
        let is_cb = self.fetch0 == 0xCB;
        let idx = is_cb as usize;
        let fetches = [self.fetch0, self.fetch1, self.fetch2];
        let desc = get_src_decode(fetches[idx], is_cb).unwrap_or(format!("{:02X}", fetches[idx]));
        format!("{desc} [{:02X}]", fetches[idx + 1])
    }
}

impl PartialEq for StackState {
    fn eq(&self, other: &Self) -> bool {
        self.timer == other.timer
        // self.fetch0 == other.fetch0
        //     && self.fetch1 == other.fetch1
        //     && self.fetch2 == other.fetch2
        //     && self.regs.eq_r16s(&other.regs)
        //     && self.ime == other.ime
        //     && self.inter == other.inter
    }
}

// const MAX_STACK_TRACES: usize = 1024;

pub struct StackTrace {
    states: Vec<StackState>,
    count: usize,
    labels: BTreeMap<u16, String>,
    countdown: Option<u64>,
}

impl StackTrace {
    fn new() -> Self {
        StackTrace {
            states: Vec::new(),
            labels: Default::default(),
            countdown: Default::default(),
            count: 0,
        }
    }

    /// parse labels found in `.sym` corresponding file
    fn load_rom_labels(&mut self, cartridge_path: &Path) {
        let sym_path = cartridge_path.with_extension("sym");
        let Ok(content) = fs::read_to_string(&sym_path) else {
            return;
        };

        let mut in_labels = false;
        self.labels = content
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                if line.starts_with('[') {
                    in_labels = line == "[labels]";
                    return None;
                }

                if !in_labels {
                    return None;
                }

                // "BANK:ADDR LABEL"
                let (bank_and_addr, label) = line.split_once(' ')?;
                let (_, saddr) = bank_and_addr.split_once(':')?;
                let addr = u16::from_str_radix(saddr, 16).ok()?;
                Some((addr, label.into()))
            })
            .collect()
    }

    /// closest label to `pc`
    fn lookup_symbol(&self, pc: u16) -> Option<(u16, &str)> {
        self.labels
            .range(..=pc)
            .next_back()
            .map(|(&addr, label)| (addr, label.as_str()))
    }

    fn lookup_label(&self, pc: u16) -> Option<&str> {
        self.lookup_symbol(pc).map(|(_, label)| label)
    }

    fn fmt_trace(&self, stack: &StackState) -> String {
        let pc = stack.regs.pc;
        let mut arr = vec![];
        let arr2 = [
            // format!("{{{}}}", stack.count),
            // stack.regs.str_pc(),
            // stack.regs.str_sp(),
            // stack.timer.to_string(),
            stack.ppu.clone(),
            stack.str_instruction(),
            stack.regs.str_r16s(),
        ];
        arr.push(arr2.join(", "));
        arr.push(
            self.lookup_symbol(pc)
                .map(|(addr, label)| format!(" ({label}+{:#X})", pc - addr))
                .unwrap_or_default(),
        );
        if stack.repeats > 1 {
            arr.push(format!(" [{}]", stack.repeats))
        }
        arr.join("")
    }
}

thread_local! {
    pub static STACK_TRACE: RefCell<StackTrace> = RefCell::new(StackTrace::new());
}

pub fn init_stack_tracing(cartridge_path: &Path) {
    STACK_TRACE.with_borrow_mut(|st| {
        st.load_rom_labels(cartridge_path);
    });

    // set panic hook to print gameboy stack trace too
    // #[cfg(debug_assertions)]
    std::panic::set_hook(Box::new(|panic_info| {
        eprintln!("{panic_info}");
        STACK_TRACE.with_borrow(|st| {
            eprintln!("--- stack trace ---");
            for stack in &st.states {
                eprintln!("{}", st.fmt_trace(stack));
            }
        });
    }));
}

fn is_ignore_label(label: Option<&str>) -> bool {
    matches!(
        label,
        Some(
            "wait_ly_with_timeout"
                | "print_string"
                | "print_string@char"
                | "print_inline_string"
                | "print_newline"
                | "print_hex4"
                | "print_hex8"
                | "print_reg_dump"
                | "memcpy"
                | "memset" //| "test"
        )
    )
}

pub fn push_stack_state(cpu: &Cpu, pe: &Peripherals) {
    enum Exit {
        No,
        Countdown,
        Failure,
    }

    let exit = STACK_TRACE.with_borrow_mut(|st| {
        let new = StackState::new(cpu, pe, st.count);
        if let Some(countdown) = &mut st.countdown {
            if *countdown == 0 {
                return Exit::Countdown;
            }
            *countdown -= 1;
        }
        st.count += 1;

        let ignore = match st.lookup_label(new.regs.pc) {
            // i don't need to show the error on screen if im headless
            Some("quit@failure") => return Exit::Failure,
            label => is_ignore_label(label),
        };

        let last_pc = st
            .states
            .last_mut()
            .map(|stack| stack.regs.pc)
            .unwrap_or_default();
        let ignore_last = is_ignore_label(st.lookup_label(last_pc));

        #[allow(clippy::match_single_binding)]
        match st.states.last_mut() {
            //Some(last) if *last == new || (ignore && ignore_last) => last.repeats += 1,
            _ => st.states.push(new),
        }

        Exit::No
    });

    // can't panic inside STACK_TRACE.with_borrow_mut()
    match exit {
        Exit::Countdown => panic!("Countdown expired"),
        Exit::Failure => panic!("Failure (early exit)"),
        _ => (),
    }
}

pub fn get_stack_trace_count() -> usize {
    STACK_TRACE.with_borrow(|st| st.count)
}

pub fn last_stack_trace() -> String {
    STACK_TRACE.with_borrow(|st| {
        format!(
            "{{{}}} {}",
            st.count,
            st.fmt_trace(st.states.last().unwrap())
        )
    })
}

pub fn start_countdown(val: u64) {
    STACK_TRACE.with_borrow_mut(|st| st.countdown = Some(val));
}
