// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::{Mutex, MutexGuard};

use sidou_sys::{
    ldr_screen_checking, ldr_screen_failed, ldr_screen_font, ldr_screen_glyphs,
    ldr_screen_progress, ldr_screen_waiting, GRID_CYAN, GRID_LIGHT_RED, GRID_WHITE,
    LDR_SCREEN_BAR_H, LDR_SCREEN_BAR_W, LDR_SCREEN_BAR_Y, LDR_SCREEN_GLYPH_H, LDR_SCREEN_H,
    LDR_SCREEN_TITLE_SCALE, LDR_SCREEN_TITLE_Y, LDR_SCREEN_W,
};
use sidou_tests::loader_screen::{assert_line, assert_status, bar_lit, colour, percent_shown, W};

const H: usize = LDR_SCREEN_H as usize;
const APP_AREA: u32 = 0x93000 - 0x4000;
const SECTOR: u32 = 0x1000;
const CORE_FAILURES: std::ops::RangeInclusive<i32> = -44..=-1;

static PANEL: Mutex<Vec<u16>> = Mutex::new(Vec::new());
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

#[no_mangle]
extern "C" fn ldr_fill(x: u32, y: u32, w: u32, h: u32, rgb565: u16) {
    let mut panel = PANEL.lock().unwrap();
    assert!(
        x + w <= LDR_SCREEN_W && y + h <= LDR_SCREEN_H,
        "a fill off the panel: {x},{y} {w}x{h}"
    );
    for row in y..y + h {
        let at = row as usize * W;
        panel[at + x as usize..at + (x + w) as usize].fill(rgb565);
    }
}

fn fresh_panel() -> MutexGuard<'static, ()> {
    let one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    *PANEL.lock().unwrap() = vec![0xDEAD; W * H];
    one
}

fn panel() -> Vec<u16> {
    PANEL.lock().unwrap().clone()
}

fn lit(fb: &[u16]) -> u32 {
    bar_lit(fb).expect("the bar is lit, then its track")
}

fn assert_percent(fb: &[u16], percent: u32) {
    assert_eq!(percent_shown(fb), Some(percent));
}

fn untouched(fb: &[u16]) -> usize {
    fb.iter().filter(|&&p| p == 0xDEAD).count()
}

#[test]
fn the_waiting_screen_names_sidou_and_what_to_do() {
    let _one = fresh_panel();
    unsafe { ldr_screen_waiting() };
    let fb = panel();
    assert_eq!(
        untouched(&fb),
        0,
        "the waiting screen covers the panel's leftover RAM"
    );
    assert_line(
        &fb,
        LDR_SCREEN_TITLE_Y,
        LDR_SCREEN_TITLE_SCALE,
        colour(GRID_CYAN),
        "SIDOU",
    );
    assert_status(
        &fb,
        colour(GRID_WHITE),
        ["UPDATE MODE", "CONNECT USB", "RUN THE INSTALLER"],
    );
}

#[test]
fn a_session_shows_checking_until_the_first_sector() {
    let _one = fresh_panel();
    unsafe {
        ldr_screen_waiting();
        ldr_screen_checking();
    }
    assert_status(&panel(), colour(GRID_WHITE), ["CHECKING", "", ""]);
}

#[test]
fn the_bar_and_percent_follow_the_write_and_only_move_forward() {
    let _one = fresh_panel();
    unsafe { ldr_screen_waiting() };
    let (mut bar, mut percent) = (0, 0);
    for done in (SECTOR..=APP_AREA).step_by(SECTOR as usize) {
        unsafe { ldr_screen_progress(done, APP_AREA) };
        let fb = panel();
        assert_status(
            &fb,
            colour(GRID_WHITE),
            ["WRITING", "DO NOT SWITCH OFF", ""],
        );
        let lit = lit(&fb);
        assert_eq!(
            lit,
            done * LDR_SCREEN_BAR_W / APP_AREA,
            "the bar at {done:#x}"
        );
        let now = done * 100 / APP_AREA;
        assert_percent(&fb, now);
        assert!(
            lit >= bar && now >= percent,
            "the bar went back at {done:#x}"
        );
        (bar, percent) = (lit, now);
    }
    assert_eq!((bar, percent), (LDR_SCREEN_BAR_W, 100));
    let bar_rows = &panel()[LDR_SCREEN_BAR_Y as usize * W..][..LDR_SCREEN_BAR_H as usize * W];
    unsafe { ldr_screen_progress(APP_AREA / 2, APP_AREA) };
    let fb = panel();
    assert_eq!(
        lit(&fb),
        LDR_SCREEN_BAR_W,
        "a smaller count leaves the bar full"
    );
    assert_percent(&fb, 100);
    assert_eq!(
        bar_rows,
        &fb[LDR_SCREEN_BAR_Y as usize * W..][..LDR_SCREEN_BAR_H as usize * W]
    );
}

#[test]
fn every_failure_shows_its_code_and_a_retry_starts_again_at_nought() {
    let _one = fresh_panel();
    unsafe { ldr_screen_waiting() };
    for code in CORE_FAILURES {
        unsafe {
            ldr_screen_progress(APP_AREA / 2, APP_AREA);
            ldr_screen_failed(code);
        }
        let fb = panel();
        let shown = format!("ERROR {code}");
        assert_status(
            &fb,
            colour(GRID_LIGHT_RED),
            ["UPDATE FAILED", &shown, "RUN THE INSTALLER"],
        );
        assert_line(
            &fb,
            LDR_SCREEN_TITLE_Y,
            LDR_SCREEN_TITLE_SCALE,
            colour(GRID_CYAN),
            "SIDOU",
        );
    }
    unsafe { ldr_screen_progress(SECTOR, APP_AREA) };
    let fb = panel();
    assert_eq!(lit(&fb), SECTOR * LDR_SCREEN_BAR_W / APP_AREA);
    assert_percent(&fb, 0);
}

#[test]
fn the_font_has_a_distinct_glyph_for_each_character() {
    let glyphs: Vec<u8> = unsafe { ldr_screen_glyphs }
        .iter()
        .map(|&c| c as u8)
        .collect();
    let font = unsafe { ldr_screen_font };
    for (i, a) in font.iter().enumerate() {
        assert!(
            a.iter().any(|&c| c != 0),
            "{:?} is blank",
            glyphs[i] as char
        );
        assert!(
            a.iter().all(|&c| c >> LDR_SCREEN_GLYPH_H == 0),
            "{:?} is taller than 7",
            glyphs[i] as char
        );
        for (k, b) in font.iter().enumerate().skip(i + 1) {
            assert_ne!(
                a, b,
                "{:?} and {:?} look the same",
                glyphs[i] as char, glyphs[k] as char
            );
        }
    }
}
