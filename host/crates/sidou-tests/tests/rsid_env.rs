// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later
use std::os::raw::c_void;

use sidou_sys::*;
use sidou_tests::psid_fixtures::*;

const FRAME: u32 = PSID_FRAME_PAL;
const LINE: u32 = PSID_LINE_PAL;
const HANDLER: u16 = 0x1100;
const LONGEST_INSTRUCTION: u32 = 8;
const KERNAL_OFF: &str = "lda #$35\nsta <$01\n";
const CIA1_QUIET: &str = "lda #$7f\nsta $dc0d\nlda $dc0d\n";
const COUNT_AND_LEAVE: &str = "inc <$fb\nlda <$fb\nsta $d400\n";

type Write = (u32, u32, u32);

struct Machine {
    env: Box<rsid_env>,
    mem: Box<[u8; 0x10000]>,
    _header: Box<psid_header>,
    #[allow(clippy::box_collection)]
    writes: Box<Vec<Write>>,
}

unsafe extern "C" fn sink(ctx: *mut c_void, cycle: u32, _chip: u32, reg: u32, value: u32) {
    unsafe { &mut *ctx.cast::<Vec<Write>>() }.push((cycle, reg, value));
}

impl Machine {
    fn new(file: &[u8]) -> Machine {
        let mut m = Machine {
            env: Box::default(),
            mem: Box::new([0; 0x10000]),
            _header: Box::new(parse(file).expect("an RSID")),
            writes: Box::default(),
        };
        unsafe {
            rsid_env_load(&mut *m.env, m.mem.as_mut_ptr(), &*m._header, file.as_ptr());
            m.env.sink = Some(sink);
            m.env.sink_ctx = std::ptr::from_mut(&mut *m.writes).cast();
            assert_eq!(rsid_env_start(&mut *m.env, 0), 0);
        }
        m
    }

    fn run(&mut self, until: u32) -> u32 {
        unsafe { rsid_env_run(&mut *self.env, until) as u32 }
    }

    fn times(&self, reg: u32) -> Vec<u32> {
        self.writes
            .iter()
            .filter(|w| w.1 == reg)
            .map(|w| w.0)
            .collect()
    }
}

fn parse(file: &[u8]) -> Result<psid_header, u32> {
    let mut h = psid_header::default();
    let mut b = file.to_vec();
    let r = unsafe { rsid_parse(b.as_mut_ptr(), b.len() as u32, &mut h) } as u32;
    assert_eq!(b, file, "the file's bytes are left as they were");
    if r == PSID_OK {
        Ok(h)
    } else {
        Err(r)
    }
}

fn vector(at: u16) -> String {
    format!(
        "lda #{}\nsta ${at:04x}\nlda #{}\nsta ${:04x}\n",
        HANDLER & 0xFF,
        HANDLER >> 8,
        at + 1
    )
}

fn ran(init: &str, handler: &str, frames: u32) -> Machine {
    let mut m = Machine::new(&rsid(&[(INIT, init), (HANDLER, handler)]));
    assert_eq!(m.run(frames * FRAME), RSID_RUN_OK);
    m
}

fn assert_every(times: &[u32], period: u32, count: usize) {
    assert!(times.len() >= count, "{} times, want {count}", times.len());
    for t in times {
        let off = (t - times[0] + LONGEST_INSTRUCTION) % period;
        assert!(
            off <= 2 * LONGEST_INSTRUCTION,
            "{t} is off the grid of {period} from {}",
            times[0]
        );
    }
    let whole = (times[times.len() - 1] - times[0] + period / 2) / period;
    assert_eq!(whole as usize, times.len() - 1, "one a period");
}

#[test]
fn the_power_on_timer_calls_the_irq_vector_at_60_hz_until_the_kernals_exit() {
    let m = ran(
        &format!("sei\n{}cli\nrts\n", vector(0x0314)),
        &format!("{COUNT_AND_LEAVE}jmp $ea31\n"),
        100,
    );
    assert_every(&m.times(0), PSID_LATCH_PAL + 1, 115);
    assert_eq!(m.env.cpu.s, 0xFF, "the stack is level");
    assert!(m.mem[0xA2] > 100, "the jiffy clock ticks");
}

#[test]
fn a_raster_interrupt_comes_on_its_line_every_frame() {
    for (line, high) in [(0x30u32, 0x1b), (0x110, 0x9b)] {
        let init = format!(
            "sei\n{CIA1_QUIET}{}lda #${high:02x}\nsta $d011\nlda #${:02x}\nsta $d012\nlda #1\nsta $d01a\ncli\nrts\n",
            vector(0x0314),
            line & 0xFF
        );
        let m = ran(
            &init,
            &format!("{COUNT_AND_LEAVE}asl $d019\njmp $ea81\n"),
            50,
        );
        let times = m.times(0);
        assert_every(&times, FRAME, 49);
        let after = times[1] % FRAME - line * LINE;
        assert!(after < 2 * LINE, "{after} cycles after line {line}");
    }
}

#[test]
fn a_raster_interrupt_left_unacknowledged_comes_again_at_once() {
    let init = format!(
        "sei\n{CIA1_QUIET}{}lda #$1b\nsta $d011\nlda #$30\nsta $d012\nlda #1\nsta $d01a\ncli\nrts\n",
        vector(0x0314)
    );
    let m = ran(&init, &format!("{COUNT_AND_LEAVE}jmp $ea81\n"), 1);
    assert!(m.times(0).len() > 50);
}

#[test]
fn the_hardware_vectors_serve_a_tune_that_switches_the_kernal_off() {
    let init = format!(
        "sei\n{CIA1_QUIET}{KERNAL_OFF}{}lda #$ff\nsta $dc04\nlda #$0f\nsta $dc05\nlda #$81\nsta $dc0d\nlda #$11\nsta $dc0e\ncli\nrts\n",
        vector(0xFFFE)
    );
    let handler = format!("pha\n{COUNT_AND_LEAVE}lda $dc0d\npla\nrti\n");
    let m = ran(&init, &handler, 20);
    assert_every(&m.times(0), 0x1000, 90);
}

#[test]
fn cia_2_interrupts_even_with_irqs_off() {
    let init = format!(
        "sei\n{CIA1_QUIET}{KERNAL_OFF}{}lda #$ff\nsta $dd04\nlda #$01\nsta $dd05\nlda #$81\nsta $dd0d\nlda #$11\nsta $dd0e\nloop:\njmp loop\n",
        vector(0xFFFA)
    );
    let handler = format!("pha\n{COUNT_AND_LEAVE}lda $dd0d\npla\nrti\n");
    let m = ran(&init, &handler, 10);
    assert_every(&m.times(0), 0x200, 380);
}

#[test]
fn an_nmi_that_is_never_acknowledged_comes_once() {
    let init = format!(
        "sei\n{CIA1_QUIET}{KERNAL_OFF}{}lda #$ff\nsta $dd04\nlda #$01\nsta $dd05\nlda #$81\nsta $dd0d\nlda #$11\nsta $dd0e\nrts\n",
        vector(0xFFFA)
    );
    let m = ran(&init, &format!("pha\n{COUNT_AND_LEAVE}pla\nrti\n"), 10);
    assert_eq!(m.times(0).len(), 1);
}

#[test]
fn a_one_shot_timer_fires_once_and_timer_b_counts_timer_as_periods() {
    let shot = format!(
        "sei\n{CIA1_QUIET}{}lda #$ff\nsta $dc04\nlda #$0f\nsta $dc05\nlda #$81\nsta $dc0d\nlda #$19\nsta $dc0e\ncli\nrts\n",
        vector(0x0314)
    );
    let leave = format!("{COUNT_AND_LEAVE}jmp $ea7e\n");
    assert_eq!(ran(&shot, &leave, 10).times(0).len(), 1);

    let chained = format!(
        "sei\n{CIA1_QUIET}{}lda #$ff\nsta $dc04\nlda #$03\nsta $dc05\nlda #9\nsta $dc06\nlda #0\nsta $dc07\nlda #$82\nsta $dc0d\nlda #$51\nsta $dc0f\nlda #$11\nsta $dc0e\ncli\nrts\n",
        vector(0x0314)
    );
    assert_every(&ran(&chained, &leave, 50).times(0), 0x400 * 10, 90);
}

#[test]
fn an_nmi_may_run_its_rti_from_the_cias_own_registers_which_acknowledges_it() {
    let init = format!(
        "sei\n{CIA1_QUIET}{KERNAL_OFF}{}lda #$40\nsta $dd0c\nlda #$ff\nsta $dd04\nlda #$01\nsta $dd05\nlda #$81\nsta $dd0d\nlda #$11\nsta $dd0e\nloop:\njmp loop\n",
        vector(0xFFFA)
    );
    let m = ran(&init, &format!("{COUNT_AND_LEAVE}jmp $dd0c\n"), 10);
    assert_every(&m.times(0), 0x200, 380);
    assert_eq!(m.env.cpu.s, 0xFD, "the stack is level");
}

#[test]
fn a_timer_starts_counting_two_cycles_after_the_write_that_starts_it() {
    let init = "sei\nlda #$ff\nsta $dd04\nlda #$00\nsta $dd05\nlda #$11\nsta $dd0e\nlda $dd04\nsta $d400\nrts\n";
    let m = ran(init, "rts\n", 1);
    assert_eq!(m.writes[0].2, 0xFF - (4 - 2));
}

#[test]
fn an_interrupt_waits_for_cli_and_then_comes_after_the_next_instruction() {
    let init = format!(
        "sei\n{}wait:\nlda $d012\ncmp #$ff\nbne wait\nlda $dc0d\nagain:\nlda $dc05\nbne again\nldx #0\ndelay:\ndex\nbne delay\nsta $d401\ncli\nsta $d402\nsta $d403\nrts\n",
        vector(0x0314)
    );
    let m = ran(&init, &format!("{COUNT_AND_LEAVE}jmp $ea31\n"), 3);
    let order: Vec<u32> = m.writes.iter().take(4).map(|w| w.1).collect();
    assert_eq!(order, [1, 2, 0, 3]);
}

#[test]
fn a_tune_that_never_returns_and_polls_the_raster_plays_every_frame() {
    let init = format!(
        "sei\nloop:\nlda $d012\ncmp #$80\nbne loop\n{COUNT_AND_LEAVE}hold:\nlda $d012\ncmp #$80\nbeq hold\njmp loop\n"
    );
    let m = ran(&init, "rts\n", 50);
    let times = m.times(0);
    assert_eq!(times.len(), 50);
    for t in times {
        assert_eq!(t % FRAME / LINE, 0x80);
    }
}

#[test]
fn the_video_standard_and_the_sub_tune_reach_init() {
    let init = "sta $d400\nlda $02a6\nsta $d401\nrts\n";
    let p = Psid::new(&[(INIT, init), (HANDLER, "rts\n")]).songs(3);
    for (flags, pal) in [(CLOCK_PAL, 1), (CLOCK_NTSC, 0)] {
        let mut m = Machine::new(&rsid_of(&p.clone().flags(flags), INIT));
        m.env.cpu.s = 0xFF;
        assert_eq!(unsafe { rsid_env_start(&mut *m.env, 3) }, 0);
        m.run(FRAME);
        let values: Vec<u32> = m.writes.iter().map(|w| w.2).collect();
        assert_eq!(values, [2, pal]);
        assert_eq!(unsafe { rsid_env_start(&mut *m.env, 4) }, -1);
    }
}

#[test]
fn a_tune_that_sets_no_raster_line_is_called_every_frame_on_pal_and_ntsc() {
    let init = format!(
        "sei\n{CIA1_QUIET}{}lda #1\nsta $d01a\ncli\nrts\n",
        vector(0x0314)
    );
    let handler = format!("{COUNT_AND_LEAVE}asl $d019\njmp $ea81\n");
    let p = Psid::new(&[(INIT, &init), (HANDLER, &handler)]);
    for (flags, frame) in [(CLOCK_PAL, FRAME), (CLOCK_NTSC, PSID_FRAME_NTSC)] {
        let mut m = Machine::new(&rsid_of(&p.clone().flags(flags), INIT));
        assert_eq!(m.run(50 * frame), RSID_RUN_OK);
        assert_every(&m.times(0), frame, 49);
    }
}

#[test]
fn what_cannot_run_stops_and_says_where() {
    for (code, why, at) in [
        ("jsr $ffd2\nrts\n", RSID_RUN_ROM, 0xFFD2),
        ("jmp $a7ae\n", RSID_RUN_ROM, 0xA7AE),
        ("nop\nbrk\n", RSID_RUN_BRK, INIT + 1),
        ("nop\n.BYTE ($02)\n", RSID_RUN_JAM, INIT + 1),
    ] {
        let mut m = Machine::new(&rsid(&[(INIT, code), (HANDLER, "rts\n")]));
        assert_eq!((m.run(FRAME), m.env.stop_pc), (why, at), "{code}");
        assert_eq!(m.run(2 * FRAME), why, "it stays stopped");
    }
}

#[test]
fn a_header_must_keep_the_formats_rules() {
    let good = rsid(&[(INIT, "rts\n"), (HANDLER, "rts\n")]);
    let h = parse(&good).unwrap();
    assert_eq!((h.load, h.init, h.play), (INIT, INIT, 0));
    let changed = |at: usize, v: &[u8]| {
        let mut b = good.clone();
        b[at..at + v.len()].copy_from_slice(v);
        parse(&b).err()
    };
    assert_eq!(changed(0, b"P"), Some(PSID_E_NOT_SID));
    assert_eq!(
        changed(12, &[0x11, 0]),
        Some(PSID_E_HEADER),
        "a play address"
    );
    assert_eq!(changed(21, &[1]), Some(PSID_E_HEADER), "a speed");
    assert_eq!(
        changed(8, &[0x10, 0]),
        Some(PSID_E_HEADER),
        "a load address"
    );
    assert_eq!(changed(0x77, &[CLOCK_PAL as u8 | 2]), Some(RSID_E_BASIC));
    assert_eq!(
        changed(0x7C, &[0, 4]),
        Some(PSID_E_LOAD),
        "loads below $07E8"
    );
    assert_eq!(
        changed(10, &[0xA0, 0]),
        Some(PSID_E_HEADER),
        "init in BASIC's ROM"
    );
    assert_eq!(
        changed(10, &[0x20, 0]),
        Some(PSID_E_HEADER),
        "init outside the data"
    );
}
