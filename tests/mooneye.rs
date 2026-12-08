use std::{cell::Cell, env, path::PathBuf, rc::Rc};

use gabers::{Gameboy, registers::Reg8};

fn run_test(rom: &str) {
    const MAX_CYCLES: u64 = 100_000_000;

    let _ = env_logger::try_init();
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let rom_path = root.join("mooneye-test-suite").join("build").join(rom);
    let mut gb = Gameboy::new_headless(&rom_path, None, None);

    let is_done = Rc::new(Cell::new(false));
    let is_done_rc = is_done.clone();
    gb.pe.on_breakpoint = Some(Box::new(move || is_done_rc.set(true)));

    let mut cycles: u64 = 0;
    while !is_done.get() {
        cycles += gb.step() as u64;
        if cycles > MAX_CYCLES {
            panic!("Test timed out");
        }
    }

    // predetermined sequence to signal success
    // this is also written over serial
    let cpu = gb.cpu;
    assert_eq!(cpu.get_reg8(Reg8::B), 3);
    assert_eq!(cpu.get_reg8(Reg8::C), 5);
    assert_eq!(cpu.get_reg8(Reg8::D), 8);
    assert_eq!(cpu.get_reg8(Reg8::E), 13);
    assert_eq!(cpu.get_reg8(Reg8::H), 21);
    assert_eq!(cpu.get_reg8(Reg8::L), 34);
}

macro_rules! decl_test {
    ($name:ident, $path:literal) => {
        #[test]
        #[allow(non_snake_case)]
        fn $name() {
            run_test($path);
        }
    };
}

// ============================================================================
// acceptance/ - Main DMG acceptance tests
// ============================================================================

decl_test!(add_sp_e_timing, "acceptance/add_sp_e_timing.gb");
decl_test!(boot_div_dmgABCmgb, "acceptance/boot_div-dmgABCmgb.gb");
decl_test!(boot_hwio_dmgABCmgb, "acceptance/boot_hwio-dmgABCmgb.gb");
decl_test!(boot_regs_dmgABC, "acceptance/boot_regs-dmgABC.gb");
decl_test!(call_cc_timing, "acceptance/call_cc_timing.gb");
decl_test!(call_cc_timing2, "acceptance/call_cc_timing2.gb");
decl_test!(call_timing, "acceptance/call_timing.gb");
decl_test!(call_timing2, "acceptance/call_timing2.gb");
decl_test!(div_timing, "acceptance/div_timing.gb");
decl_test!(ei_sequence, "acceptance/ei_sequence.gb");
decl_test!(ei_timing, "acceptance/ei_timing.gb");
decl_test!(halt_ime0_ei, "acceptance/halt_ime0_ei.gb");
decl_test!(
    halt_ime0_nointr_timing,
    "acceptance/halt_ime0_nointr_timing.gb"
);
decl_test!(halt_ime1_timing, "acceptance/halt_ime1_timing.gb");
decl_test!(if_ie_registers, "acceptance/if_ie_registers.gb");
decl_test!(intr_timing, "acceptance/intr_timing.gb");
decl_test!(jp_cc_timing, "acceptance/jp_cc_timing.gb");
decl_test!(jp_timing, "acceptance/jp_timing.gb");
decl_test!(ld_hl_sp_e_timing, "acceptance/ld_hl_sp_e_timing.gb");
decl_test!(oam_dma_restart, "acceptance/oam_dma_restart.gb");
decl_test!(oam_dma_start, "acceptance/oam_dma_start.gb");
decl_test!(oam_dma_timing, "acceptance/oam_dma_timing.gb");
decl_test!(pop_timing, "acceptance/pop_timing.gb");
decl_test!(push_timing, "acceptance/push_timing.gb");
decl_test!(rapid_di_ei, "acceptance/rapid_di_ei.gb");
decl_test!(ret_cc_timing, "acceptance/ret_cc_timing.gb");
decl_test!(ret_timing, "acceptance/ret_timing.gb");
decl_test!(reti_intr_timing, "acceptance/reti_intr_timing.gb");
decl_test!(reti_timing, "acceptance/reti_timing.gb");
decl_test!(rst_timing, "acceptance/rst_timing.gb");

// acceptance/bits/
decl_test!(bits_mem_oam, "acceptance/bits/mem_oam.gb");
decl_test!(bits_reg_f, "acceptance/bits/reg_f.gb");
decl_test!(bits_unused_hwio_GS, "acceptance/bits/unused_hwio-GS.gb");

// acceptance/instr/
decl_test!(instr_daa, "acceptance/instr/daa.gb");

// acceptance/interrupts/
decl_test!(interrupts_ie_push, "acceptance/interrupts/ie_push.gb");

// acceptance/oam_dma/
decl_test!(oam_dma_basic, "acceptance/oam_dma/basic.gb");
decl_test!(oam_dma_reg_read, "acceptance/oam_dma/reg_read.gb");

// acceptance/ppu/
decl_test!(ppu_intr_2_0_timing, "acceptance/ppu/intr_2_0_timing.gb");
decl_test!(
    ppu_intr_2_mode0_timing,
    "acceptance/ppu/intr_2_mode0_timing.gb"
);
decl_test!(
    ppu_intr_2_mode0_timing_sprites,
    "acceptance/ppu/intr_2_mode0_timing_sprites.gb"
);
decl_test!(
    ppu_intr_2_mode3_timing,
    "acceptance/ppu/intr_2_mode3_timing.gb"
);
decl_test!(
    ppu_intr_2_oam_ok_timing,
    "acceptance/ppu/intr_2_oam_ok_timing.gb"
);
decl_test!(ppu_stat_irq_blocking, "acceptance/ppu/stat_irq_blocking.gb");
decl_test!(ppu_stat_lyc_onoff, "acceptance/ppu/stat_lyc_onoff.gb");

// acceptance/ppu/ (-GS suffix tests for Game Boy Sharp)
decl_test!(
    ppu_hblank_ly_scx_timing_GS,
    "acceptance/ppu/hblank_ly_scx_timing-GS.gb"
);
decl_test!(
    ppu_intr_1_2_timing_GS,
    "acceptance/ppu/intr_1_2_timing-GS.gb"
);
decl_test!(ppu_lcdon_timing_GS, "acceptance/ppu/lcdon_timing-GS.gb");
decl_test!(
    ppu_lcdon_write_timing_GS,
    "acceptance/ppu/lcdon_write_timing-GS.gb"
);
decl_test!(
    ppu_vblank_stat_intr_GS,
    "acceptance/ppu/vblank_stat_intr-GS.gb"
);

// acceptance/timer/
decl_test!(timer_div_write, "acceptance/timer/div_write.gb");
decl_test!(timer_rapid_toggle, "acceptance/timer/rapid_toggle.gb");
decl_test!(timer_tim00, "acceptance/timer/tim00.gb");
decl_test!(
    timer_tim00_div_trigger,
    "acceptance/timer/tim00_div_trigger.gb"
);
decl_test!(timer_tim01, "acceptance/timer/tim01.gb");
decl_test!(
    timer_tim01_div_trigger,
    "acceptance/timer/tim01_div_trigger.gb"
);
decl_test!(timer_tim10, "acceptance/timer/tim10.gb");
decl_test!(
    timer_tim10_div_trigger,
    "acceptance/timer/tim10_div_trigger.gb"
);
decl_test!(timer_tim11, "acceptance/timer/tim11.gb");
decl_test!(
    timer_tim11_div_trigger,
    "acceptance/timer/tim11_div_trigger.gb"
);
decl_test!(timer_tima_reload, "acceptance/timer/tima_reload.gb");
decl_test!(
    timer_tima_write_reloading,
    "acceptance/timer/tima_write_reloading.gb"
);
decl_test!(
    timer_tma_write_reloading,
    "acceptance/timer/tma_write_reloading.gb"
);
