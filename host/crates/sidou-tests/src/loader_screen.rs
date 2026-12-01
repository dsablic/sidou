// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use sidou_sys::{
    grid_palette, ldr_screen_font, ldr_screen_glyphs, GRID_BLACK, GRID_CYAN, GRID_DARK_GREY,
    GRID_WHITE, LDR_SCREEN_ADVANCE, LDR_SCREEN_BAR_W, LDR_SCREEN_BAR_X, LDR_SCREEN_BAR_Y,
    LDR_SCREEN_FIRST_LINE_Y, LDR_SCREEN_GLYPH_H, LDR_SCREEN_HEADLINE_SCALE, LDR_SCREEN_HEADLINE_Y,
    LDR_SCREEN_LINE_SCALE, LDR_SCREEN_PERCENT_Y, LDR_SCREEN_SECOND_LINE_Y, LDR_SCREEN_W,
};

pub const W: usize = LDR_SCREEN_W as usize;
pub const PERCENT_MAX: u32 = 100;

pub fn colour(index: u32) -> u16 {
    unsafe { grid_palette[index as usize] }
}

fn glyph(c: char) -> Option<[u8; 5]> {
    if c == ' ' {
        return None;
    }
    let glyphs = unsafe { &ldr_screen_glyphs };
    let at = glyphs
        .iter()
        .position(|&g| g as u8 == c as u8)
        .unwrap_or_else(|| panic!("the loader's font has no {c:?}"));
    Some(unsafe { ldr_screen_font[at] })
}

pub fn band(text: &str, scale: u32, ink: u16) -> Vec<u16> {
    let (scale, rows) = (scale as usize, (LDR_SCREEN_GLYPH_H * scale) as usize);
    let mut out = vec![colour(GRID_BLACK); W * rows];
    if text.is_empty() {
        return out;
    }
    let advance = LDR_SCREEN_ADVANCE as usize * scale;
    let left = (W - (text.len() * LDR_SCREEN_ADVANCE as usize - 1) * scale) / 2;
    for (i, c) in text.chars().enumerate() {
        let Some(columns) = glyph(c) else { continue };
        for (col, dots) in columns.iter().enumerate() {
            for row in (0..LDR_SCREEN_GLYPH_H as usize).filter(|r| dots >> r & 1 == 1) {
                for dy in 0..scale {
                    let x = left + i * advance + col * scale;
                    let at = (row * scale + dy) * W + x;
                    out[at..at + scale].fill(ink);
                }
            }
        }
    }
    out
}

pub fn line_reads(fb: &[u16], y: u32, scale: u32, ink: u16, text: &str) -> bool {
    let expected = band(text, scale, ink);
    let at = y as usize * W;
    fb[at..at + expected.len()] == expected[..]
}

pub fn assert_line(fb: &[u16], y: u32, scale: u32, ink: u16, text: &str) {
    assert!(
        line_reads(fb, y, scale, ink, text),
        "the line at y {y} does not read {text:?}"
    );
}

pub fn assert_status(fb: &[u16], headline_ink: u16, lines: [&str; 3]) {
    assert_line(
        fb,
        LDR_SCREEN_HEADLINE_Y,
        LDR_SCREEN_HEADLINE_SCALE,
        headline_ink,
        lines[0],
    );
    let white = colour(GRID_WHITE);
    assert_line(
        fb,
        LDR_SCREEN_FIRST_LINE_Y,
        LDR_SCREEN_LINE_SCALE,
        white,
        lines[1],
    );
    assert_line(
        fb,
        LDR_SCREEN_SECOND_LINE_Y,
        LDR_SCREEN_LINE_SCALE,
        white,
        lines[2],
    );
}

pub fn percent_line(percent: u32) -> String {
    format!("{percent}%")
}

pub fn percent_shown(fb: &[u16]) -> Option<u32> {
    let white = colour(GRID_WHITE);
    (0..=PERCENT_MAX).find(|&p| {
        line_reads(
            fb,
            LDR_SCREEN_PERCENT_Y,
            LDR_SCREEN_LINE_SCALE,
            white,
            &percent_line(p),
        )
    })
}

pub fn bar_lit(fb: &[u16]) -> Option<u32> {
    let row = &fb[LDR_SCREEN_BAR_Y as usize * W..][..W];
    let bar = &row[LDR_SCREEN_BAR_X as usize..(LDR_SCREEN_BAR_X + LDR_SCREEN_BAR_W) as usize];
    let lit = bar.iter().take_while(|&&p| p == colour(GRID_CYAN)).count();
    bar[lit..]
        .iter()
        .all(|&p| p == colour(GRID_DARK_GREY))
        .then_some(lit as u32)
}
