// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::panel::KEY0;
use common::{build_and_firmware, firmware, max_diff, render_host, Machine, FS, HALF_FRAMES};
use sidou_tests::signal_metrics::estimate_f0;

const RUN_MS: u64 = 900;
const BOOT_MS_MAX: u64 = 400;
const A4_KEY: u8 = KEY0 + 16;
const A4: u8 = 69;
const TONE_HZ: f64 = 440.0;
const MAX_SILENT_HALVES: usize = 4;
const MAX_NOTE_BLOCK: usize = 16;
const SETTLE_MS: f64 = 100.0;
const AUDIBLE_PEAK_AT_THE_CHIPS: f64 = 2000.0;
const STORE_BYTES: [u8; 4] = [0x53, 0x49, 0xD0, 0x0A];
const XIP_PLAIN_WINDOW_FLASH: u32 = 0x93000;
const SFCENC_CON: u32 = 0x40300;
const SFCENC_UNENC_H: u32 = 0x40308;
const SFCENC_UNENC_L: u32 = 0x4030C;
const SFCENC_PLAIN_WINDOW_ON: u32 = 1 << 1;
const XIP_WINDOW_TOP: u32 = 0x07FF_FFFF;

const SWRESET: u8 = 0x01;
const DISPOFF: u8 = 0x28;
const SLPOUT: u8 = 0x11;
const CASET: u8 = 0x2A;
const GAMMA: &[u8] = &[
    0xD0, 0x0D, 0x14, 0x0B, 0x0B, 0x07, 0x3A, 0x44, 0x50, 0x08, 0x13, 0x13, 0x2D, 0x32,
];
const M_VAVE_PANEL_SETUP: &[(u8, &[u8])] = &[
    (SWRESET, &[]),
    (DISPOFF, &[]),
    (SLPOUT, &[]),
    (0xB2, &[0x0C, 0x0C, 0x0C, 0x00, 0x33]),
    (0xB7, &[0x56]),
    (0xBB, &[0x18]),
    (0xC0, &[0x2C]),
    (0xC2, &[0x01]),
    (0xC3, &[0x1F]),
    (0xC4, &[0x20]),
    (0xC6, &[0x0F]),
    (0xD0, &[0xA6, 0xA1]),
    (0xE0, GAMMA),
    (0xE1, GAMMA),
    (0x36, &[0x00]),
    (0x3A, &[0x55]),
    (0xE7, &[0x00]),
    (0x51, &[0xFF]),
    (0x21, &[]),
    (0x13, &[]),
];
const RESET_TO_COMMAND_MS: f64 = 5.0;
const RESET_TO_WAKE_MS: f64 = 150.0;
const OFF_TO_WAKE_MS: f64 = 100.0;
const WAKE_TO_COMMAND_MS: f64 = 120.0;

#[test]
fn boots_and_plays_a_held_key_sample_exact() {
    let Some((build, fw)) = build_and_firmware("the boot test") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    m.key(A4_KEY, true);
    m.run_ms(RUN_MS);

    let audio = &m.soc.periph.audio;
    let frames = audio.len() / 2;
    let expected_frames = (RUN_MS - BOOT_MS_MAX) as f64 / 1000.0 * FS;
    assert!(
        frames as f64 > expected_frames,
        "{frames} frames of audio in {RUN_MS} ms, expected over {expected_frames:.0}: \
         the audio interrupt is not running"
    );
    let (left, right): (Vec<i16>, Vec<i16>) = audio
        .as_chunks::<2>()
        .0
        .iter()
        .map(|f| (f[0], f[1]))
        .unzip();
    assert_eq!(
        left, right,
        "every effect slot is off at boot: L and R must match"
    );

    let mut best: Option<(usize, usize)> = None;
    let mut min_diff = i32::MAX;
    'search: for silent in 0..=MAX_SILENT_HALVES {
        if audio[..2 * silent * HALF_FRAMES].iter().any(|&s| s != 0) {
            break;
        }
        let played = &audio[2 * silent * HALF_FRAMES..];
        for k in 0..MAX_NOTE_BLOCK {
            let host = render_host(played.len() / 2, A4, k, &[]);
            let d = max_diff(played, &host);
            min_diff = min_diff.min(d);
            if d == 0 {
                best = Some((silent, k));
                break 'search;
            }
        }
    }
    let tail = &left[(SETTLE_MS / 1000.0 * FS) as usize..];
    let peak = tail.iter().map(|&s| i32::from(s).abs()).max().unwrap_or(0);
    let x: Vec<f32> = tail.iter().map(|&s| f32::from(s)).collect();
    let f0 = estimate_f0(&x, FS, 100.0, 2000.0);
    let report = serde_json::json!({
        "run_ms": RUN_MS,
        "frames": frames,
        "audio_halves": m.soc.periph.audio_halves,
        "instructions": m.steps,
        "isr_instructions": m.isr_steps,
        "max_block_instructions": m.alnk_blocks.iter().max(),
        "silent_halves": best.map(|b| b.0),
        "note_block": best.map(|b| b.1),
        "min_max_sample_diff_vs_host": min_diff,
        "peak": peak,
        "f0_hz": f0,
        "expected_hz": TONE_HZ,
    });
    println!("{report}");
    let out = build.join("sidou_boot.json");
    std::fs::write(&out, report.to_string())
        .unwrap_or_else(|e| panic!("write report {}: {e}", out.display()));

    assert!(
        best.is_some(),
        "the firmware's audio matches no host render with the note-on in blocks \
         0..{MAX_NOTE_BLOCK}: closest max difference {min_diff} LSB"
    );
    assert!(
        f64::from(peak) > AUDIBLE_PEAK_AT_THE_CHIPS * f64::from(common::boot_gain()),
        "the output is silent (peak {peak})"
    );
    assert!(
        (f0 / TONE_HZ - 1.0).abs() < 0.005,
        "the tone is at {f0:.2} Hz, expected {TONE_HZ} Hz"
    );
}

#[test]
fn the_audio_and_the_keys_start_before_the_display() {
    let Some(fw) = firmware("the boot order test") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    m.key(A4_KEY, true);
    let (mut audio_at, mut note_at, mut display_at) = (None, None, None);
    let mut seen = 0;
    while m.ms() < RUN_MS && display_at.is_none() {
        m.run_ms(1);
        let audio = &m.soc.periph.audio;
        if audio_at.is_none() && !audio.is_empty() {
            audio_at = Some(m.ms());
        }
        if note_at.is_none() && audio[seen..].iter().any(|&s| s != 0) {
            note_at = Some(m.ms());
        }
        seen = audio.len();
        if m.soc.lcd.display_on {
            display_at = Some(m.ms());
        }
    }
    println!(
        "first audio at {audio_at:?} ms, the held key heard at {note_at:?} ms, the display on \
         at {display_at:?} ms from power-on"
    );
    let display_at = display_at.expect("the display came on");
    let audio_at = audio_at.expect("the audio started");
    let note_at = note_at.expect("the key played");
    assert!(
        audio_at < display_at,
        "the audio started at {audio_at} ms, after the display at {display_at} ms"
    );
    assert!(
        note_at < display_at,
        "the key played at {note_at} ms, after the display came on at {display_at} ms"
    );
    assert!(audio_at < BOOT_MS_MAX, "the audio started at {audio_at} ms");
}

#[test]
fn the_panel_gets_its_whole_setup_in_order_after_its_waits() {
    let Some(fw) = firmware("the panel setup test") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    m.lcd_commands = Some(Vec::new());
    while m.ms() < RUN_MS && !m.soc.lcd.display_on {
        m.run_ms(1);
    }
    let log = m.lcd_commands.take().expect("the commands were noted");
    let setup: Vec<_> = log.iter().take_while(|c| c.code != CASET).collect();
    let sent: Vec<(u8, &[u8])> = setup.iter().map(|c| (c.code, &c.params[..])).collect();
    assert_eq!(
        sent, M_VAVE_PANEL_SETUP,
        "the panel's setup before the first window"
    );
    let per_ms = m.soc.periph.cycle_of_ms(1) as f64;
    let ms_between = |from: usize, to: usize| (setup[to].cycle - setup[from].cycle) as f64 / per_ms;
    let (reset, off, wake, first_setting) = (0, 1, 2, 3);
    println!(
        "SWRESET to DISPOFF {:.1} ms, DISPOFF to SLPOUT {:.1} ms, SLPOUT to the setup {:.1} ms",
        ms_between(reset, off),
        ms_between(off, wake),
        ms_between(wake, first_setting)
    );
    assert!(ms_between(reset, off) >= RESET_TO_COMMAND_MS);
    assert!(ms_between(reset, wake) >= RESET_TO_WAKE_MS);
    assert!(ms_between(off, wake) >= OFF_TO_WAKE_MS);
    assert!(ms_between(wake, first_setting) >= WAKE_TO_COMMAND_MS);
}

#[test]
fn the_store_reads_through_a_plain_xip_window() {
    use fm1_core::Bus;
    let Some(fw) = firmware("the plain window test") else {
        return;
    };
    let mut m = Machine::boot_blank(&fw.image);
    let lo = sidou_sys::STORE_LO as usize;
    m.soc.flash.mem[lo..lo + 4].copy_from_slice(&STORE_BYTES);
    let xip = |off: u32| 0x0200_0000 + off - 0x4000;
    let mut audio_at = None;
    let cycles = m.soc.periph.cycle_of_ms(1) / 10;
    while m.ms() < BOOT_MS_MAX && audio_at.is_none() {
        m.run_cycles(cycles);
        if !m.soc.periph.audio.is_empty() {
            audio_at = Some(m.ms());
        }
    }
    let low = m.soc.read32(SFCENC_UNENC_L) == xip(XIP_PLAIN_WINDOW_FLASH);
    let high = m.soc.read32(SFCENC_UNENC_H) == XIP_WINDOW_TOP;
    let on = m.soc.read32(SFCENC_CON) & SFCENC_PLAIN_WINDOW_ON != 0;
    assert!(audio_at.is_some(), "the audio did not start");
    assert!(low, "the window's low end is not flash 0x93000");
    assert!(high, "the window's high end");
    assert!(on, "SFCENC_CON's plain-window bit");
    assert_eq!(
        m.soc.read32(xip(sidou_sys::STORE_LO)),
        u32::from_le_bytes(STORE_BYTES),
        "the store's first word through XIP"
    );
    assert_eq!(m.soc.read32(xip(sidou_sys::STORE_HI - 4)), 0xFFFF_FFFF);
    assert_eq!(&m.soc.flash.mem[lo..lo + 4], &STORE_BYTES);
    assert!(m.soc.flash.mem[lo + 4..sidou_sys::STORE_HI as usize]
        .iter()
        .all(|&b| b == 0xFF));
}

#[test]
fn the_jit_settles_the_flash_as_the_stepped_run_does() {
    let Some(fw) = firmware("the JIT settle test") else {
        return;
    };
    let mut m = Machine::boot_blank(&fw.image);
    m.run_ms(common::SETTLE_MS);
    assert!(
        m.soc.flash.mem == common::settled_flash(&fw.image),
        "the JIT's settled flash differs from the stepped run's"
    );
}
