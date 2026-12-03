// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::panel::{
    chord, holding, press, select_menu_item, turn, turn_time, A4_KEY, ALGORITHM, ARP, ENV, GLO,
    HOME, K1, K2, K3, K4, KEY0, LFO, PLAY, PRESETS, REC, SELECT, SEQ, UI_WAIT_MS,
};
use common::*;
use fm1_core::Bus;
use sidou_sys::*;
use sidou_tests::song::{SngSpec, Song};
use sidou_tests::song_embed;

const PLAY_MS: u64 = 10_000;
const MAX_SILENT_HALVES: usize = 4;
const AUDIBLE_PEAK: i32 = 1000;
const PRESS_MS: u64 = 30;
const DURING_STEP_MS: u64 = 100;
const SAMPLES_A_CALL: usize = 880;
const CALLS_A_ROW: usize = 6;
const CUTOFF_MIDDLE: u16 = 1024;
const CUTOFF_DETENT: u16 = 32;
const CUTOFF_DOWN_TO_64: i32 = -30;
const CUTOFF_64: u16 = CUTOFF_MIDDLE - 30 * CUTOFF_DETENT;
const BAR_ROWS: u32 = 16;
const LEAD_FIRST_BAR_PATTERN: u32 = 4;
const SPECTRUM_WINDOW: usize = 8192;
const BRIGHTNESS_HZ: f64 = 1500.0;
const DARKER_THAN: f64 = 0.85;
const SAME_WITHIN: f64 = 0.05;
const SONG_HOOK_WRITE_ROW: u32 = 1;
const SONG_HOOK_INSERT_ROW: u32 = 2;
const SONG_HOOK_DELETE_ROW: u32 = 3;
const SONG_HOOK_REQUEST_BYTES: u32 = 20;
const SONG_HOOK_A: u32 = 4;
const SONG_HOOK_B: u32 = 8;
const SONG_HOOK_CELL: u32 = 12;
const A1: u8 = 12 + 9;
const C3: u8 = 36;
const A4: u8 = 4 * 12 + 9;
const PAGES_TO_TABLE: usize = 5;
const PAGES_TO_INSTR: usize = 4;
const SNG_SUBTUNES: usize = 100;
const BUDGET_CALLS: u32 = 3000;
const BUDGET_CALLS_MIN: u32 = 2900;
const GENERATED_SEEDS: u64 = 40;
const DIGI_KICK_INSTRUMENT: u8 = GT2_KIT_DRUMS as u8 + 1;

fn press_up_at_once(m: &mut Machine, id: u8) {
    m.key(id, true);
    m.run_ms(PRESS_MS);
    m.key(id, false);
}

fn transport(fw: &Firmware) -> u32 {
    fw.symbol("song_transport")
}

fn field32(m: &mut Machine, fw: &Firmware, offset: usize) -> u32 {
    m.soc.read32(transport(fw) + offset as u32)
}

fn inject(m: &mut Machine, fw: &Firmware, song: &Song) {
    let base = fw.symbol("__song_region");
    for (i, &b) in song.bytes().iter().enumerate() {
        m.soc.write8(base + i as u32, b);
    }
}

fn region_song(m: &mut Machine, fw: &Firmware) -> Song {
    let mut song = Song::device();
    let base = fw.symbol("__song_region");
    let bytes = unsafe {
        std::slice::from_raw_parts_mut(song.ptr_mut().cast::<u8>(), SONG_REGION_BYTES as usize)
    };
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = m.soc.read8(base + i as u32);
    }
    song
}

fn set_cell(song: &mut Song, pattern: u32, row: u32, cell: [u8; 4]) {
    let mut edit = gt2_edit::default();
    unsafe {
        assert_eq!(
            gt2_set_row(song.ptr_mut(), pattern, row, cell.as_ptr(), &mut edit),
            GT2_OK
        );
        gt2_edit_commit(song.ptr_mut(), &edit);
    }
}

fn cell_of(song: &Song, pattern: u32, row: u32) -> [u8; 4] {
    let d = unsafe { gt2_pattern_data(song.ptr(), pattern).add(4 * row as usize) };
    unsafe { std::slice::from_raw_parts(d, 4) }
        .try_into()
        .unwrap()
}

fn key_note(key: u8) -> u8 {
    (GT2_FIRSTNOTE + PANEL_BASE_NOTE + u32::from(key) - 12) as u8
}

fn first_pattern_of_voice(song: &Song, voice: u32) -> u32 {
    u32::from(unsafe { *gt2_order_data(song.ptr(), 0, voice) })
}

fn adopt_the_auditions_setup_chunks(actual: &Song, expected: &mut Song) {
    let setup = [
        sidou_tests::song::TAG_CHPA,
        sidou_tests::song::TAG_CHPB,
        sidou_tests::song::TAG_OPTS,
        sidou_tests::song::TAG_KEYS,
        sidou_tests::song::TAG_SLOT,
        sidou_tests::song::TAG_MIDI,
    ];
    for (tag, data) in actual.ext_chunks() {
        if tag != sidou_tests::song::TAG_LOCK && expected.ext_find(tag).is_none() {
            assert!(
                setup.contains(&tag),
                "unexpected audition metadata tag {tag:#x}"
            );
            assert_eq!(expected.ext_set(tag, &data), 0);
        }
    }
}

fn open_song_pages(m: &mut Machine, pages: usize, each_ms: u64) {
    for _ in 0..pages {
        press(m, SEQ);
        m.run_ms(each_ms);
    }
}

fn plain_play(
    song: &Song,
    play_block: usize,
    b_use: Option<usize>,
    rewrite: Option<usize>,
) -> SongPlay<'_> {
    SongPlay {
        song,
        play_block,
        ccs: &[],
        ticks: &[],
        edits: &[],
        stop_block: None,
        b_use_block: b_use,
        b_rewrite_block: rewrite,
    }
}

fn assert_the_locked_bar_is_darker_and_the_next_as_it_was(p: &Played, locked: &Song, plain: &Song) {
    let frames = (p.play_block + 400) * HALF_FRAMES + 40 * CALLS_A_ROW * SAMPLES_A_CALL;
    let host = |s: &Song| render_host_song(frames, &plain_play(s, p.play_block, p.b_use, p.b_use));
    let (locked, unlocked) = (host(locked), host(plain));
    let brightness = |v: &[i16], from: usize| {
        let left: Vec<f32> = v
            .iter()
            .step_by(2)
            .skip(from)
            .take(SPECTRUM_WINDOW)
            .map(|&s| f32::from(s))
            .collect();
        power_above(&left, BRIGHTNESS_HZ)
    };
    let from = p.play_block * HALF_FRAMES + 20 * SAMPLES_A_CALL;
    let dark = brightness(&locked, from);
    let bright = brightness(&unlocked, from);
    let two_bars_on = from + 2 * BAR_ROWS as usize * CALLS_A_ROW * SAMPLES_A_CALL;
    let (l2, p2) = (
        brightness(&locked, two_bars_on),
        brightness(&unlocked, two_bars_on),
    );
    println!(
        "the power above 1.5 kHz (the whole mix: the bass and drums are not filtered): the \
         locked bar {dark:.4}, unlocked {bright:.4}; two bars on {l2:.4} and {p2:.4}"
    );
    assert!(
        dark < DARKER_THAN * bright,
        "the locked bar is not darker: {dark} against {bright}"
    );
    assert!(
        (l2 - p2).abs() <= SAME_WITHIN * p2,
        "the song's cutoff did not return: {l2} against {p2}"
    );
}

struct Played {
    audio: Vec<i16>,
    play_block: usize,
    command_blocks: Vec<usize>,
    b_use: Option<usize>,
}

fn play(
    fw: &Firmware,
    song: Option<&Song>,
    ms: u64,
    during: impl FnMut(&mut Machine, u64),
) -> Played {
    play_after(fw, song, ms, |_| {}, during)
}

fn play_after(
    fw: &Firmware,
    song: Option<&Song>,
    ms: u64,
    before: impl FnOnce(&mut Machine),
    during: impl FnMut(&mut Machine, u64),
) -> Played {
    play_at_pot(fw, None, song, ms, before, during)
}

fn play_at_pot(
    fw: &Firmware,
    pot: Option<u16>,
    song: Option<&Song>,
    ms: u64,
    before: impl FnOnce(&mut Machine),
    mut during: impl FnMut(&mut Machine, u64),
) -> Played {
    let mut m = Machine::boot(&fw.image);
    if let Some(v) = pot {
        m.pot(v);
    }
    let chips = fw.chips();
    let t = transport(fw);
    m.snapshot_bytes = vec![
        chips + ilp32::reg_ring_chips::ticks as u32,
        t + ilp32::song_ctl::applied as u32,
        fw.symbol("b_on"),
    ];
    m.snapshot_buffer(Some((fw.symbol("abuf"), 1)));
    run_past_boot(&mut m, fw);
    if let Some(s) = song {
        inject(&mut m, fw, s);
    }
    before(&mut m);
    press_up_at_once(&mut m, PLAY);
    let mut elapsed = PRESS_MS;
    while elapsed < ms {
        during(&mut m, elapsed);
        m.run_ms(DURING_STEP_MS);
        elapsed += DURING_STEP_MS;
    }
    let play_block = field32(&mut m, fw, ilp32::song_ctl::play_block) as usize;
    assert!(play_block > 0, "PLAY never reached the interrupt");
    let mut command_blocks = Vec::new();
    let mut applied = None;
    let mut b_use = None;
    for (i, snap) in m.buffer_snapshots.iter().enumerate() {
        if b_use.is_none() && snap.bytes[2] != 0 {
            b_use = Some(i);
        }
        if let Some(a) = applied {
            for _ in 0..snap.bytes[1].wrapping_sub(a) {
                command_blocks.push(i);
            }
        }
        applied = Some(snap.bytes[1]);
    }
    Played {
        audio: m.soc.periph.audio.clone(),
        play_block: play_block - 1,
        command_blocks,
        b_use,
    }
}

fn matches(p: &Played, host: impl Fn(usize, Option<usize>) -> Vec<i16>) -> Result<usize, i32> {
    let mut closest = i32::MAX;
    let rewrites: Vec<Option<usize>> = match p.b_use {
        Some(b) => (b.saturating_sub(1)..=b + 1).map(Some).collect(),
        None => vec![None],
    };
    for silent in 0..=MAX_SILENT_HALVES {
        if p.audio[..2 * silent * HALF_FRAMES].iter().any(|&v| v != 0) {
            break;
        }
        let played = &p.audio[2 * silent * HALF_FRAMES..];
        for &r in &rewrites {
            let want = host(played.len() / 2, r);
            let d = max_diff(played, &want);
            closest = closest.min(d);
            if d == 0 {
                return Ok(silent);
            }
        }
    }
    Err(closest)
}

fn demo() -> Song {
    device_song(&song_embed::sng(), None)
}

fn check_song(name: &str, fw: &Firmware, song: Option<&Song>) -> Played {
    check_song_after(name, fw, song, |_| {})
}

fn check_song_after(
    name: &str,
    fw: &Firmware,
    song: Option<&Song>,
    before: impl FnOnce(&mut Machine),
) -> Played {
    let p = play_after(fw, song, PLAY_MS, before, |_, _| {});
    let s = song.map_or_else(demo, |s| {
        let mut c = Song::device();
        c.copy_from(s);
        c
    });
    let r = matches(&p, |frames, rewrite| {
        render_host_song(frames, &plain_play(&s, p.play_block, p.b_use, rewrite))
    });
    let peak = p
        .audio
        .iter()
        .map(|&v| i32::from(v).abs())
        .max()
        .unwrap_or(0);
    println!(
        "{name}: PLAY at block {}, {} frames, peak {peak}: {r:?}",
        p.play_block,
        p.audio.len() / 2
    );
    assert!(
        peak > AUDIBLE_PEAK,
        "{name}: the song is silent (peak {peak}): the comparison would be vacuous"
    );
    assert!(
        r.is_ok(),
        "{name}: the firmware's song differs from the host's: closest {r:?} LSB"
    );
    p
}

#[test]
fn play_plays_the_first_song_bit_exact_with_the_host() {
    let Some((_, fw)) = build_and_firmware("the song test") else {
        return;
    };
    let p = check_song("sidou-loop", &fw, None);
    println!("{} blocks from power-on to the play", p.play_block);
}

#[test]
fn a_four_note_tracker_phrase_is_the_expected_song_and_plays_bit_exact() {
    let Some((_, fw)) = build_and_firmware("the TRACKER phrase test") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    let mut expected = demo();
    let pattern = first_pattern_of_voice(&expected, 0);
    press(&mut m, SEQ);
    m.run_ms(300);
    press(&mut m, SEQ);
    m.run_ms(500);
    press(&mut m, REC);
    for (row, key) in [16u8, 18, 20, 23].into_iter().enumerate() {
        press(&mut m, KEY0 + key);
        m.run_ms(300);
        let mut cell = cell_of(&expected, pattern, row as u32);
        cell[0] = key_note(key);
        cell[1] = 1;
        set_cell(&mut expected, pattern, row as u32, cell);
    }
    let actual = region_song(&mut m, &fw);
    assert_eq!(
        actual.write(false),
        expected.write(false),
        "the panel programmed the expected GT2 data"
    );
    adopt_the_auditions_setup_chunks(&actual, &mut expected);
    assert_eq!(
        actual.write(true),
        expected.write(true),
        "the panel programmed the expected phrase"
    );
    check_song("TRACKER four-note phrase", &fw, Some(&actual));
}

fn step_toggle(song: &mut Song, pattern: u32, row: u32) {
    let rows = unsafe { gt2_pattern_rows(song.ptr(), pattern) } - 1;
    let cell = |s: &Song, r: u32| -> [u8; 4] {
        let d = unsafe {
            std::slice::from_raw_parts(gt2_pattern_data(s.ptr(), pattern), 4 * rows as usize)
        };
        d[4 * r as usize..4 * r as usize + 4].try_into().unwrap()
    };
    let is_note = |n: u8| (GT2_FIRSTNOTE as u8..=GT2_LASTNOTE as u8).contains(&n);
    let write = |s: &mut Song, r: u32, c: [u8; 4]| set_cell(s, pattern, r, c);
    let mut c = cell(song, row);
    let next = (row + 1 < rows).then(|| cell(song, row + 1));
    if is_note(c[0]) {
        let after_note = row > 0 && is_note(cell(song, row - 1)[0]);
        c[0] = if after_note {
            GT2_KEYOFF as u8
        } else {
            GT2_REST as u8
        };
        c[1] = 0;
        write(song, row, c);
        if let Some(mut n) = next {
            if n[0] == GT2_KEYOFF as u8 && n[1] == 0 && n[2] == 0 {
                n[0] = GT2_REST as u8;
                write(song, row + 1, n);
            }
        }
    } else {
        c[0] = GT2_FIRSTNOTE as u8 + C3;
        c[1] = 1;
        write(song, row, c);
        if let Some(mut n) = next {
            if n[0] == GT2_REST as u8 {
                n[0] = GT2_KEYOFF as u8;
                write(song, row + 1, n);
            }
        }
    }
}

#[test]
fn a_pattern_programmed_on_step_is_the_expected_song_and_plays_bit_exact() {
    let Some((_, fw)) = build_and_firmware("the STEP programming test") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    let mut expected = demo();
    let pattern = first_pattern_of_voice(&expected, 1);
    let rows = unsafe { gt2_pattern_rows(expected.ptr(), pattern) } - 1;
    press(&mut m, SEQ);
    m.run_ms(500);
    m.turn(SELECT, 1);
    m.run_ms(300);
    let step_key = |k: u32| KEY0 + k as u8;
    for step in [2u32, 9, 12, 5, 2] {
        press(&mut m, step_key(step));
        m.run_ms(400);
        step_toggle(&mut expected, pattern, step);
    }
    assert!(rows >= BAR_ROWS);
    const LOCKED_STEP: u32 = 7;
    const CUTOFF_UP_CLICKS: i32 = 4;
    const SET_SAWTOOTH_CLICKS: i32 = 2;
    holding(&mut m, step_key(LOCKED_STEP), |m| {
        m.turn(K1, CUTOFF_UP_CLICKS);
        m.run_ms(300);
    });
    m.run_ms(300);
    let free = (0..BAR_ROWS)
        .find(|&r| r != LOCKED_STEP && cell_of(&expected, pattern, r)[2] == 0)
        .expect("a row with no command");
    holding(&mut m, step_key(free), |m| {
        m.turn(K4, SET_SAWTOOTH_CLICKS);
        m.run_ms(300);
    });
    m.run_ms(300);
    let mut c = cell_of(&expected, pattern, free);
    c[2] = 7;
    c[3] = 0x21;
    set_cell(&mut expected, pattern, free, c);
    let actual = region_song(&mut m, &fw);
    assert_eq!(
        actual.write(false),
        expected.write(false),
        "the keys programmed the expected GT2 data"
    );
    adopt_the_auditions_setup_chunks(&actual, &mut expected);
    assert_eq!(
        unsafe {
            song_lock_put(
                expected.ptr_mut(),
                pattern,
                LOCKED_STEP,
                SONG_LOCK_CUTOFF,
                u32::from(CUTOFF_MIDDLE) + CUTOFF_UP_CLICKS as u32 * u32::from(CUTOFF_DETENT),
            )
        },
        0
    );
    assert_eq!(
        actual.write(true),
        expected.write(true),
        "the keys programmed the expected song, lock included"
    );
    check_song("STEP-programmed pattern", &fw, Some(&actual));
}

fn open_groove(m: &mut Machine) {
    const PAST_THE_LAST_PAGE: i32 = 8;
    press(m, SEQ);
    m.run_ms(500);
    m.turn(ALGORITHM, PAST_THE_LAST_PAGE);
    m.run_ms(300);
}

#[test]
fn shuffle_set_on_step_is_voice_1s_funktempo_and_plays_bit_exact_with_the_host() {
    let Some((_, fw)) = build_and_firmware("the STEP swing test") else {
        return;
    };
    const SHUFFLE_AT_SPEED_6: [[u8; 2]; 2] = [[8, 4], [4, 8]];
    const STRAIGHT_TO_SHUFFLE: i32 = 2;
    const CMD_FUNKTEMPO: u8 = 0x0e;
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    let mut expected = region_song(&mut m, &fw);
    let first = first_pattern_of_voice(&expected, 0);
    assert_eq!(
        cell_of(&expected, first, 0)[2],
        0,
        "the first row plays at speed 6 with no command"
    );
    open_groove(&mut m);
    m.turn(K1, STRAIGHT_TO_SHUFFLE);
    m.run_ms(SWING_WRITTEN_MS);
    let end = unsafe { lab_song_table_end(expected.ptr(), GT2_STBL) } as usize;
    for (k, pair) in SHUFFLE_AT_SPEED_6.into_iter().enumerate() {
        for (side, value) in pair.into_iter().enumerate() {
            let mut edit = gt2_edit::default();
            unsafe {
                let song = expected.ptr_mut();
                assert_eq!(
                    gt2_set_table(
                        song,
                        GT2_STBL,
                        (end + k) as u32,
                        side as u32,
                        value,
                        &mut edit
                    ),
                    GT2_OK
                );
                gt2_edit_commit(song, &edit);
            }
        }
    }
    let (long_first, short_first) = ((end + 1) as u8, (end + 2) as u8);
    let voice_1: Vec<u32> = (0..LOOP_PATTERNS).map(|k| first + k).collect();
    for &p in &voice_1 {
        for row in 0..BAR_ROWS {
            let mut cell = cell_of(&expected, p, row);
            let data = match row % 4 {
                0 if p == first && row == 0 => long_first,
                1 => long_first,
                3 => short_first,
                _ => continue,
            };
            cell[2] = CMD_FUNKTEMPO;
            cell[3] = data;
            set_cell(&mut expected, p, row, cell);
        }
    }
    let actual = region_song(&mut m, &fw);
    assert_eq!(
        actual.write(true),
        expected.write(true),
        "the panel wrote SIDOU LOOP's eighth-note shuffle into voice 1's patterns"
    );
    check_song("shuffled song", &fw, Some(&actual));
}

const SWING_WRITTEN_MS: u64 = 3000;
const LOOP_PATTERNS: u32 = 4;
const BASS: u8 = 1;
const LISTEN_MS: u64 = 2000;
const HEARD_WITHIN_MS: u64 = 1200;

struct RowTicks {
    tail: u32,
}

impl RowTicks {
    fn new(m: &mut Machine, fw: &Firmware) -> Self {
        RowTicks {
            tail: field32(m, fw, ilp32::song_ctl::ev_head),
        }
    }

    fn read(&mut self, m: &mut Machine, fw: &Firmware, channel: u8) -> Vec<(u32, u8)> {
        let head = field32(m, fw, ilp32::song_ctl::ev_head);
        assert!(
            head.wrapping_sub(self.tail) <= SONG_EVENT_RING,
            "the event ring overran"
        );
        let mut out = Vec::new();
        while self.tail != head {
            let e = transport(fw)
                + ilp32::song_ctl::ev as u32
                + (self.tail % SONG_EVENT_RING) * ilp32::song_event::SIZE as u32;
            let flags = m.soc.read8(e + ilp32::song_event::flags as u32);
            if u32::from(flags) & GT2_EV_ROW != 0 && flags >> 5 == channel {
                out.push((
                    u32::from(m.soc.read16(e + ilp32::song_event::frame as u32)),
                    m.soc.read8(e + ilp32::song_event::row as u32),
                ));
            }
            self.tail = self.tail.wrapping_add(1);
        }
        out
    }

    fn listen(
        &mut self,
        m: &mut Machine,
        fw: &Firmware,
        channel: u8,
        ms: u64,
    ) -> Vec<(u64, u32, u8)> {
        const STEP_MS: u64 = 100;
        let mut out = Vec::new();
        for _ in 0..ms / STEP_MS {
            m.run_ms(STEP_MS);
            let now = m.ms();
            out.extend(
                self.read(m, fw, channel)
                    .into_iter()
                    .map(|(call, row)| (now, call, row)),
            );
        }
        out
    }
}

fn offbeat_delays(rows: &[(u64, u32, u8)], offbeat: u8) -> Vec<(u64, u32)> {
    rows.windows(usize::from(offbeat) + 1)
        .filter(|w| w[0].2.is_multiple_of(4) && w[usize::from(offbeat)].2 == w[0].2 + offbeat)
        .map(|w| {
            (
                w[0].0,
                w[usize::from(offbeat)].1.wrapping_sub(w[0].1) & 0xffff,
            )
        })
        .collect()
}

fn all_at(heard: &[(u64, u32)], want: u32) -> bool {
    !heard.is_empty() && heard.iter().all(|h| h.1 == want)
}

fn heard_after(heard: &[(u64, u32)], want: u32, turned: u64) -> Option<u64> {
    let first = heard.iter().position(|h| h.1 == want)?;
    all_at(&heard[first..], want).then(|| heard[first].0 - turned)
}

fn swing_heard_on_step(
    name: &str,
    song: Option<&Song>,
    channel: u8,
    offbeat: u8,
    frames: [u32; 4],
) {
    let Some((_, fw)) = build_and_firmware(name) else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    if let Some(s) = song {
        inject(&mut m, &fw, s);
    }
    press_up_at_once(&mut m, PLAY);
    m.run_ms(500);
    open_groove(&mut m);
    let mut ticks = RowTicks::new(&mut m, &fw);
    let heard = offbeat_delays(&ticks.listen(&mut m, &fw, channel, LISTEN_MS), offbeat);
    assert!(all_at(&heard, frames[0]), "STRAIGHT: {heard:?}");
    let turn = |m: &mut Machine, steps: i32, level: usize, ticks: &mut RowTicks| {
        let at = m.ms();
        m.turn(K1, steps);
        let heard = offbeat_delays(&ticks.listen(m, &fw, channel, LISTEN_MS), offbeat);
        let first = heard_after(&heard, frames[level], at);
        println!(
            "{name}: level {level}: offbeat {} frames after the beat from {first:?} ms after the turn",
            frames[level]
        );
        assert!(
            first.is_some_and(|ms| ms <= HEARD_WITHIN_MS),
            "level {level}: {heard:?}"
        );
    };
    for level in 1..frames.len() {
        turn(&mut m, 1, level, &mut ticks);
    }
    press_up_at_once(&mut m, PLAY);
    m.run_ms(300);
    press_up_at_once(&mut m, PLAY);
    m.run_ms(500);
    let _ = ticks.read(&mut m, &fw, channel);
    let heard = offbeat_delays(&ticks.listen(&mut m, &fw, channel, LISTEN_MS), offbeat);
    assert!(all_at(&heard, frames[3]), "HARD after a restart: {heard:?}");
    turn(&mut m, -3, 0, &mut ticks);
}

#[test]
fn every_swing_level_moves_sidou_loops_offbeat_eighths_at_once_and_straight_brings_them_back() {
    const OFFBEAT_EIGHTH: u8 = 2;
    swing_heard_on_step(
        "the SIDOU LOOP swing timing test",
        None,
        BASS,
        OFFBEAT_EIGHTH,
        [12, 14, 16, 18],
    );
}

#[test]
fn every_swing_level_moves_a_sixteenth_songs_offbeat_sixteenths_at_once() {
    const OFFBEAT_SIXTEENTH: u8 = 1;
    let mut spec = SngSpec::new();
    let mut ins = [0u8; 25];
    ins[..9].copy_from_slice(&[0x09, 0xa0, 1, 1, 0, 0, 0, 2, 0x09]);
    spec.instr = vec![ins];
    spec.tables = vec![
        vec![(0x41, 0x00), (0xff, 0x00)],
        vec![(0x88, 0x00), (0xff, 0x00)],
        vec![],
        vec![],
    ];
    let sixteenths: Vec<[u8; 4]> = (0..BAR_ROWS)
        .map(|r| [GT2_FIRSTNOTE as u8 + C3 + (r % 2) as u8 * 12, 1, 0, 0])
        .collect();
    let rest = vec![sidou_tests::song::REST; BAR_ROWS as usize];
    spec.patterns = vec![sixteenths, rest.clone(), rest]
        .into_iter()
        .map(|p| (p, [0xff, 0, 0, 0]))
        .collect();
    let song = device_song(&spec.encode(), None);
    swing_heard_on_step(
        "the sixteenth swing timing test",
        Some(&song),
        0,
        OFFBEAT_SIXTEENTH,
        [6, 7, 8, 9],
    );
}

#[test]
fn euclid_hits_set_on_step_are_the_lanes_steps_and_play_bit_exact_with_the_host() {
    let Some((_, fw)) = build_and_firmware("the STEP Euclid test") else {
        return;
    };
    const HITS: u32 = 5;
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    let song = region_song(&mut m, &fw);
    let pattern = first_pattern_of_voice(&song, 0);
    let rows = unsafe { gt2_pattern_rows(song.ptr(), pattern) } - 1;
    open_groove(&mut m);
    m.turn(K2, HITS as i32);
    m.run_ms(UI_WAIT_MS);
    let mut rhythm = [0u8; SONG_GEN_EUCLID_ROWS as usize];
    unsafe { song_gen_bjorklund(HITS, rows, rhythm.as_mut_ptr()) };
    let actual = region_song(&mut m, &fw);
    let hits: Vec<u8> = (0..rows)
        .map(|r| {
            let n = cell_of(&actual, pattern, r)[0];
            u8::from((GT2_FIRSTNOTE..=GT2_LASTNOTE).contains(&u32::from(n)))
        })
        .collect();
    assert_eq!(
        hits,
        rhythm[..rows as usize],
        "E({HITS},{rows}) on voice 1's lane"
    );
    check_song("Euclid lane", &fw, Some(&actual));
}

#[test]
fn a_ratchet_set_on_step_is_a_copy_of_the_steps_instrument_and_plays_bit_exact_with_the_host() {
    let Some((_, fw)) = build_and_firmware("the STEP ratchet test") else {
        return;
    };
    const X2: i32 = 1;
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    let song = region_song(&mut m, &fw);
    let pattern = first_pattern_of_voice(&song, 0);
    let before = cell_of(&song, pattern, 0);
    open_groove(&mut m);
    press(&mut m, KEY0);
    m.turn(K4, X2);
    m.run_ms(UI_WAIT_MS);
    let actual = region_song(&mut m, &fw);
    let after = cell_of(&actual, pattern, 0);
    assert_eq!(
        (after[0], after[2], after[3]),
        (before[0], before[2], before[3])
    );
    unsafe {
        assert_eq!(song_ratchet_count(actual.ptr(), u32::from(after[1])), 2);
        assert_eq!(
            song_ratchet_base(actual.ptr(), u32::from(after[1])),
            u32::from(before[1])
        );
    }
    check_song("ratcheted step", &fw, Some(&actual));
}

#[test]
fn a_page_copied_on_step_pastes_with_its_locks_over_power_on_garbage_and_plays_bit_exact_with_the_host(
) {
    let Some((_, fw)) = build_and_firmware("the STEP copy and paste test") else {
        return;
    };
    const NOINIT: std::ops::Range<u32> = 0x01C7_C000..0x01C7_FD50;
    const POWER_ON_GARBAGE: u32 = 0xA5C3_5A3C;
    let clip = fw.symbol("step_clip_state");
    let size = size_of::<step_clip>() as u32;
    assert!(
        NOINIT.contains(&clip) && NOINIT.contains(&(clip + size - 1)),
        "the clipboard at {clip:#x}, outside NOINIT"
    );
    let mut m = Machine::boot(&fw.image);
    for a in (clip..clip + size).step_by(4) {
        m.soc.write32(a, POWER_ON_GARBAGE);
    }
    run_past_boot(&mut m, &fw);
    press(&mut m, SEQ);
    m.run_ms(500);
    let (from, to) = {
        let song = region_song(&mut m, &fw);
        let (from, to) = (
            first_pattern_of_voice(&song, 0),
            first_pattern_of_voice(&song, 1),
        );
        let page = |p| {
            (0..BAR_ROWS)
                .map(|r| cell_of(&song, p, r))
                .collect::<Vec<_>>()
        };
        assert_ne!(page(from), page(to), "the lanes differ before the paste");
        (from, to)
    };
    holding(&mut m, KEY0, |m| {
        m.turn(K1, CUTOFF_DOWN_TO_64);
        m.run_ms(300);
    });
    m.run_ms(100);
    press(&mut m, ENV);
    m.run_ms(UI_WAIT_MS);
    m.turn(SELECT, 1);
    m.run_ms(UI_WAIT_MS);
    press(&mut m, LFO);
    m.run_ms(2000);
    let actual = region_song(&mut m, &fw);
    let page = |p| {
        (0..BAR_ROWS)
            .map(|r| cell_of(&actual, p, r))
            .collect::<Vec<_>>()
    };
    assert_eq!(page(to), page(from), "the page is on voice 2's lane");
    let mut got = vec![song_lock::default(); SONG_LOCKS_MAX as usize];
    let n = unsafe { song_ext_get_locks(actual.ptr(), got.as_mut_ptr(), SONG_LOCKS_MAX) } as usize;
    let at_row_0: Vec<_> = got[..n]
        .iter()
        .filter(|l| l.row == 0 && l.param == SONG_LOCK_CUTOFF as u8)
        .map(|l| (u32::from(l.pattern), l.value))
        .collect();
    assert_eq!(
        at_row_0
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>(),
        [(from, CUTOFF_64), (to, CUTOFF_64)].into(),
        "the lock came with the row"
    );
    check_song("pasted page", &fw, Some(&actual));
}

#[test]
fn a_held_step_and_k1_darkens_that_step_bit_exact_with_the_host() {
    let Some((_, fw)) = build_and_firmware("the STEP lock spectrum test") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    press(&mut m, SEQ);
    m.run_ms(500);
    for step in 0..BAR_ROWS as u8 {
        holding(&mut m, KEY0 + step, |m| {
            m.turn(K1, CUTOFF_DOWN_TO_64);
            m.run_ms(300);
        });
        m.run_ms(100);
    }
    let song = region_song(&mut m, &fw);
    let mut got = vec![song_lock::default(); SONG_LOCKS_MAX as usize];
    let n = unsafe { song_ext_get_locks(song.ptr(), got.as_mut_ptr(), SONG_LOCKS_MAX) } as usize;
    let got: Vec<_> = got[..n]
        .iter()
        .map(|l| (l.pattern, l.row, l.param, l.value))
        .collect();
    let want: Vec<_> = (0..BAR_ROWS as u8)
        .map(|r| {
            (
                LEAD_FIRST_BAR_PATTERN as u8,
                r,
                SONG_LOCK_CUTOFF as u8,
                CUTOFF_64,
            )
        })
        .collect();
    assert_eq!(got, want, "a lock on each of the bar's 16 steps");
    let plain = demo();
    assert_eq!(song.write(false), plain.write(false), "no step was toggled");
    let p = check_song("STEP-locked lead", &fw, Some(&song));
    assert_the_locked_bar_is_darker_and_the_next_as_it_was(&p, &song, &plain);
}

#[test]
fn an_instrument_page_edit_changes_the_next_notes_bit_exact_with_the_host() {
    let Some((_, fw)) = build_and_firmware("the INSTR edit audio test") else {
        return;
    };
    let source = demo();
    let old = source.raw().instr[0][GT2_INS_AD as usize];
    let value = old.saturating_add(16);
    assert_ne!(old, value);
    let mut m = Machine::boot(&fw.image);
    let t = transport(&fw);
    let ad = fw.symbol("__song_region") + ilp32::gt2_song::instr as u32 + GT2_INS_AD;
    m.snapshot_bytes = vec![
        fw.chips() + ilp32::reg_ring_chips::ticks as u32,
        t + ilp32::song_ctl::applied as u32,
        fw.symbol("b_on"),
        ad,
    ];
    m.snapshot_buffer(Some((fw.symbol("abuf"), 1)));
    run_past_boot(&mut m, &fw);
    open_song_pages(&mut m, PAGES_TO_INSTR, 400);
    assert_eq!(top_view(&mut m, &fw), fw.symbol("song_pages_instr_view"));
    press_up_at_once(&mut m, PLAY);
    m.run_ms(1000);
    m.turn(K1, 1);
    m.run_ms(2000);
    assert_eq!(
        m.soc.read8(ad),
        value,
        "INSTR changed the selected instrument's AD byte"
    );
    let play_block = field32(&mut m, &fw, ilp32::song_ctl::play_block) as usize - 1;
    let edit_block = m
        .buffer_snapshots
        .iter()
        .enumerate()
        .find(|(i, snap)| *i >= play_block && snap.bytes[3] == value)
        .map(|(i, _)| i)
        .expect("the instrument edit reached a rendered block");
    let b_use = m
        .buffer_snapshots
        .iter()
        .position(|snap| snap.bytes[2] != 0);
    let actual = region_song(&mut m, &fw);
    let mut expected = demo();
    let mut expected_edit = gt2_edit::default();
    unsafe {
        assert_eq!(
            gt2_set_instr(expected.ptr_mut(), 1, GT2_INS_AD, value, &mut expected_edit),
            GT2_OK
        );
        gt2_edit_commit(expected.ptr_mut(), &expected_edit);
    }
    assert_eq!(actual.write(false), expected.write(false));
    let played = Played {
        audio: m.soc.periph.audio.clone(),
        play_block,
        command_blocks: Vec::new(),
        b_use,
    };
    let primitive: SongPrim =
        Box::new(move |s, edit| unsafe { gt2_set_instr(s, 1, GT2_INS_AD, value, edit) });
    let edits = vec![(edit_block, primitive)];
    let make = |rewrite, with_edit| SongPlay {
        song: &source,
        play_block,
        ccs: &[],
        ticks: &[],
        edits: if with_edit { &edits } else { &[] },
        stop_block: None,
        b_use_block: b_use,
        b_rewrite_block: rewrite,
    };
    let before_edit = Played {
        audio: played.audio[..2 * (edit_block - 2) * HALF_FRAMES].to_vec(),
        play_block,
        command_blocks: Vec::new(),
        b_use,
    };
    let baseline = matches(&before_edit, |frames, rewrite| {
        render_host_song(frames, &make(rewrite, false))
    });
    assert!(
        baseline.is_ok(),
        "INSTR navigation changed audio before its edit: {baseline:?}"
    );
    let result = matches(&played, |frames, rewrite| {
        render_host_song(frames, &make(rewrite, true))
    });
    println!("INSTR edit AD {old:02X}->{value:02X}, block {edit_block}, bit-exact: {result:?}");
    assert!(
        result.is_ok(),
        "INSTR audio differs from the independently edited host: {result:?}"
    );
    let frames = played.audio.len() / 2;
    let edited = render_host_song(frames, &make(b_use, true));
    let clean = render_host_song(frames, &make(b_use, false));
    assert!(
        max_diff(&edited, &clean) > 0,
        "AD edit must actually change the next notes' sound"
    );
}

#[test]
fn the_first_song_is_bit_exact_while_red_moon_rite_plays_it() {
    let Some((_, fw)) = build_and_firmware("the song test under RED MOON RITE") else {
        return;
    };
    let f = &fw;
    check_song_after("sidou-loop under RED MOON RITE", &fw, None, |m| {
        press(m, HOME);
        m.run_ms(700);
        select_menu_item(m, VIEWS_MENU_SCENE as i32);
        m.turn(ALGORITHM, 1);
        m.run_ms(4000);
        assert_eq!(
            top_view(m, f),
            f.symbol("scene_view_view"),
            "SCENE did not open"
        );
        m.turn(SELECT, -1);
        m.run_ms(1000);
        let which = f.symbol("ui") + (ilp32::views::scene + ilp32::scene_view::which) as u32;
        assert_eq!(
            u32::from(m.soc.read8(which)),
            SCENE_RMR,
            "not RED MOON RITE"
        );
    });
}

#[test]
fn the_first_song_at_multispeed_4_is_bit_exact_with_the_host() {
    let Some((_, fw)) = build_and_firmware("the song test") else {
        return;
    };
    let mut o = sidou_tests::player::default_options();
    o.multispeed = 4;
    let song = device_song(&song_embed::sng(), Some(&o));
    check_song("sidou-loop x4", &fw, Some(&song));
}

#[test]
fn the_song_region_is_64_kib_at_pools_start_and_ram_keeps_its_free_minimum() {
    let Some((build, fw)) = build_and_firmware("the map test") else {
        return;
    };
    let region = fw.symbol("__song_region");
    let end = fw.symbol("__song_region_end");
    assert_eq!(end - region, 65_536);
    assert_eq!(region % 4096, 0);
    let elf = read(&build.join("platform/fm1/sidou_app.elf"), "firmware ELF");
    use object::{Object, ObjectSection};
    let file = object::File::parse(&*elf).unwrap();
    let size = |name: &str| file.section_by_name(name).map_or(0, |s| s.size());
    const RAM_START: u32 = 0x01C0_E000;
    const POOL_START: u32 = 0x01C1_E000;
    const POOL_BYTES: u64 = 0x59F00;
    let ram_bytes = u64::from(POOL_START - RAM_START);
    let ram_used = size(".data") + size(".bss") + size(".song_ram");
    let ram_free = ram_bytes - ram_used;
    let pool_free = POOL_BYTES - size(".pool");
    assert_eq!(region, POOL_START, "the region starts POOL");
    assert_eq!(
        u64::from(POOL_START) + POOL_BYTES + 256,
        u64::from(fw.symbol("_ustack_lo")),
        "POOL ends at the user stack's guard band"
    );
    assert_eq!(
        (fw.symbol("_ustack_lo"), fw.symbol("_ustack_top")),
        (USER_STACK.start, USER_STACK.end)
    );
    assert_eq!(
        (fw.symbol("_sstack_lo"), fw.symbol("_sstack_top")),
        (SYSTEM_STACK.start, SYSTEM_STACK.end)
    );
    println!(
        "RAM region: {} used of {ram_bytes}, {ram_free} free; POOL: {} used of {POOL_BYTES}, \
         {pool_free} free; together {} free; RAMTEXT {} bytes",
        ram_used,
        size(".pool"),
        ram_free + pool_free,
        size(".ram_text")
    );
    assert!(
        ram_free >= REGION_FREE_MIN && pool_free >= REGION_FREE_MIN,
        "each region keeps {REGION_FREE_MIN} free: RAM region {ram_free}, POOL {pool_free}"
    );
    assert!(
        ram_free + pool_free >= FREE_RAM_MIN,
        "free RAM under {FREE_RAM_MIN}"
    );
}

const BENCH_NAME_CELLS: u32 = 0;
const BENCH_SWAPS: u32 = 1;
const BENCH_NO_EDITS: u32 = 2;
const BENCH_ROW_CELLS: u32 = 3;
const BENCH_PUNCH: u32 = 4;
const SWAPS_EVERY: usize = 4;
const ROW_DELTA_BLOCKS: u32 = 192;

struct Bench {
    blocks: Vec<u64>,
    edits_main: u64,
    analysis: u64,
    derive: u64,
    calls: u32,
    commands: u32,
    error: i32,
}

const SONG_ADDR: u32 = 0x01CA_0000;
const PARAM_ADDR: u32 = 0x01CB_0000;

fn bench(build: &std::path::Path, song: &Song, sub: u32, blocks: u32, kind: u32) -> Bench {
    bench_bytes(build, song.bytes(), sub, blocks, kind)
}

fn bench_bytes(build: &std::path::Path, song: &[u8], sub: u32, blocks: u32, kind: u32) -> Bench {
    let r = run_with(build, "sid_bench_song", 3 + 2 * blocks as usize, |soc| {
        for (i, &b) in song.iter().enumerate() {
            soc.write8(SONG_ADDR + i as u32, b);
        }
        for (i, v) in [sub, blocks, kind].into_iter().enumerate() {
            soc.write32(PARAM_ADDR + 4 * i as u32, v);
        }
    });
    let error = r.words[2] as i32;
    let calls = r.words[3];
    Bench {
        blocks: (0..blocks as usize).map(|b| r.phases[3 + 2 * b]).collect(),
        edits_main: (1..blocks as usize)
            .map(|b| r.phases[2 + 2 * b])
            .max()
            .unwrap_or(0),
        analysis: r.phases[0],
        derive: r.phases[1],
        calls,
        commands: r.words[4],
        error,
    }
}

fn row_delta_apply_cost(build: &std::path::Path) -> u64 {
    let song = demo();
    let baseline = bench(build, &song, 0, ROW_DELTA_BLOCKS, BENCH_NO_EDITS);
    let rows = bench(build, &song, 0, ROW_DELTA_BLOCKS, BENCH_ROW_CELLS);
    assert_eq!(baseline.error, 0);
    assert_eq!(rows.error, 0);
    assert!(
        baseline.commands > 0,
        "the fixture must have sent its play command"
    );
    assert_eq!(
        baseline.calls, rows.calls,
        "the player's clock is unchanged"
    );
    assert_eq!(
        baseline.commands, rows.commands,
        "kind 3 adds no player commands"
    );
    let additional = baseline
        .blocks
        .iter()
        .zip(&rows.blocks)
        .skip(1)
        .map(|(&before, &after)| {
            after
                .checked_sub(before)
                .expect("isolated row applies cannot make the player's block cheaper")
        })
        .max()
        .unwrap();
    assert!(
        additional > 0,
        "kind 3 must execute real row-delta accounting"
    );
    println!(
        "eight isolated row applies: maximum block {} -> {}, additional {additional} instructions \
         including loop/call overhead; player calls {} in both runs",
        baseline.blocks.iter().skip(1).max().unwrap(),
        rows.blocks.iter().skip(1).max().unwrap(),
        rows.calls
    );
    additional
}

#[test]
fn real_row_delta_accounting_is_included_in_the_interrupt_cost() {
    let Some((build, _)) = build_and_firmware("the row-delta apply microcase") else {
        return;
    };
    let additional = row_delta_apply_cost(&build);
    assert_within_budget(
        "eight isolated row applies a sample",
        additional as f64 / HALF_FRAMES as f64,
        PLAYER_WORST_BLOCK,
    );
}

fn budget_songs() -> Vec<(String, Song, u32)> {
    let mut v = Vec::new();
    for (name, sng) in gt2_ref::examples() {
        for sub in 0..gt2_ref::subtunes(&sng) {
            for ms in [1u8, 4] {
                let mut o = sidou_tests::player::default_options();
                o.multispeed = ms;
                v.push((
                    format!("{name} {sub} x{ms}"),
                    device_song(&sng, Some(&o)),
                    sub,
                ));
            }
            if sub == 0 {
                v.push((format!("{name} {sub} locked"), locked(&sng), sub));
                v.push((format!("{name} {sub} chance"), chanced(&sng), sub));
            }
        }
    }
    v
}

fn chanced(sng: &[u8]) -> Song {
    let mut song = device_song(sng, None);
    let mut n = 0;
    for p in 0..GT2_MAX_PATTERNS {
        let rows = unsafe { gt2_pattern_rows(song.ptr(), p) };
        for row in 0..rows.saturating_sub(1) {
            if n == SONG_LOCKS_MAX {
                return song;
            }
            if unsafe { song_lock_put(song.ptr_mut(), p, row, SONG_LOCK_CHANCE, 50) } == 0 {
                n += 1;
            }
        }
    }
    song
}

fn locked(sng: &[u8]) -> Song {
    let mut song = device_song(sng, None);
    let mut pats: Vec<u32> = Vec::new();
    for ch in 0..3 {
        if let Some((entries, _)) = song.order(0, ch) {
            for e in entries {
                if e < 0xd0 && !pats.contains(&u32::from(e)) {
                    pats.push(u32::from(e));
                }
            }
        }
    }
    let values = [
        (SONG_LOCK_CUTOFF, 300),
        (SONG_LOCK_RESONANCE, 9),
        (SONG_LOCK_FILTER_MODE, 1),
        (SONG_LOCK_ROUTE, 1),
        (SONG_LOCK_PULSE, 0x400),
    ];
    let mut n = 0;
    'fill: for row in 0..128u32 {
        for &p in &pats {
            if row + 1 >= unsafe { gt2_pattern_rows(song.ptr(), p) } {
                continue;
            }
            for &(param, v) in &values {
                if n == SONG_LOCKS_MAX {
                    break 'fill;
                }
                assert_eq!(
                    unsafe { song_lock_put(song.ptr_mut(), p, row, param, v) },
                    0
                );
                n += 1;
            }
        }
    }
    song
}

#[test]
fn the_players_worst_block_fits_its_budget() {
    let Some((build, _)) = build_and_firmware("the player's budget") else {
        return;
    };
    let mut worst = (0u64, String::new());
    let mut worst_edits_without_a_call = 0u64;
    let mut worst_call_beyond_the_edits = 0u64;
    let mut edits_main = 0u64;
    let (mut analysis, mut derive) = (0u64, 0u64);
    let mut songs = budget_songs();
    for seed in 0..GENERATED_SEEDS {
        let g = gt2_ref::gen::generate(seed);
        if g.options.multiplier == 0 || g.options.multiplier > SONG_MULTISPEED_MAX {
            continue;
        }
        let mut o = sidou_tests::player::default_options();
        o.multispeed = g.options.multiplier as u8;
        o.hr_adsr = g.options.hr_adsr as u16;
        o.optimize_pulse = g.options.optimize_pulse as u8;
        o.optimize_realtime = g.options.optimize_realtime as u8;
        for sub in 0..u32::from(g.sng[SNG_SUBTUNES]) {
            songs.push((
                format!("seed {seed} {sub}"),
                device_song(&g.sng, Some(&o)),
                sub,
            ));
        }
    }
    struct Job<'a> {
        name: &'a str,
        song: Vec<u8>,
        sub: u32,
        blocks: u32,
        kind: u32,
    }
    let mut jobs = Vec::new();
    for (name, song, sub) in &songs {
        let ms = unsafe {
            let mut o = gt2_options::default();
            song_ext_get_options(song.ptr(), &mut o);
            u32::from(o.multispeed.max(1))
        };
        let blocks = (BUDGET_CALLS * SAMPLES_A_CALL as u32 / ms / HALF_FRAMES as u32) + 8;
        for kind in [BENCH_NAME_CELLS, BENCH_SWAPS] {
            if kind == BENCH_SWAPS && !jobs.len().is_multiple_of(SWAPS_EVERY) {
                continue;
            }
            jobs.push(Job {
                name,
                song: song.bytes().to_vec(),
                sub: *sub,
                blocks,
                kind,
            });
        }
    }
    let runs = jobs.len();
    let results = par_map(&jobs, |j| {
        bench_bytes(&build, &j.song, j.sub, j.blocks, j.kind)
    });
    for (j, b) in jobs.iter().zip(&results) {
        let Job { name, kind, .. } = j;
        let a_subtune_the_packed_song_does_not_hold = b.error != 0;
        if a_subtune_the_packed_song_does_not_hold {
            continue;
        }
        assert!(b.calls >= BUDGET_CALLS_MIN, "{name}: {} calls", b.calls);
        analysis = analysis.max(b.analysis);
        derive = derive.max(b.derive);
        let max = *b.blocks.iter().max().unwrap();
        let min = *b.blocks.iter().skip(1).min().unwrap();
        worst_edits_without_a_call = worst_edits_without_a_call.max(min);
        worst_call_beyond_the_edits = worst_call_beyond_the_edits.max(max - min);
        edits_main = edits_main.max(b.edits_main);
        if max > worst.0 {
            worst = (
                max,
                format!(
                    "{name} ({})",
                    if *kind == BENCH_NAME_CELLS {
                        "cells"
                    } else {
                        "swaps"
                    }
                ),
            );
        }
    }
    let row_delta = row_delta_apply_cost(&build);
    let charged = worst.0 + row_delta;
    let per_sample = charged as f64 / HALF_FRAMES as f64;
    let headroom = AUDIO_TARGET
        - (SID_WORST_BLOCK_TWO_CHIPS + TAP_PER_SAMPLE + ISR_OVERHEAD)
        - SLOTS_SWITCH_WORST
        - per_sample;
    println!(
        "the player's worst block: {} + {row_delta} isolated row-apply instructions = {charged} \
         instructions ({per_sample:.1} a sample, budget \
         {PLAYER_WORST_BLOCK}) in {}; a block of 8 edits and no call {worst_edits_without_a_call}, a call at most \
         {worst_call_beyond_the_edits} besides; over {} runs of {} songs; the main loop's sending of 8 edits at \
         most {edits_main}. The play's analysis at most {analysis} instructions (all its slices), a \
         whole derivation {derive}. With two chips at their worst ({SID_WORST_BLOCK_TWO_CHIPS}), \
         the tap, the ISR and the slots' worst switching block ({SLOTS_SWITCH_WORST}): \
         {headroom:.1} instructions a sample left of {AUDIO_TARGET}",
        worst.0,
        worst.1,
        runs,
        songs.len()
    );
    assert!(
        per_sample <= PLAYER_WORST_BLOCK,
        "the player's worst block costs {per_sample:.1} a sample (in {}), over {PLAYER_WORST_BLOCK}",
        worst.1
    );
    assert!(
        u64::from(SONG_FF_CALLS) * charged <= u64::from(SONG_SLICE_INSTRUCTIONS),
        "{SONG_FF_CALLS} calls of {worst_call_beyond_the_edits} are over the slice of {SONG_SLICE_INSTRUCTIONS}"
    );
}

#[test]
fn every_player_pad_of_punch_held_keeps_the_players_worst_block_in_its_budget() {
    let Some((build, _)) = build_and_firmware("the player's budget under PUNCH") else {
        return;
    };
    let songs = budget_songs();
    let worst = |kind: u32| {
        let runs = par_map(&songs, |(_, song, sub)| {
            let ms = unsafe {
                let mut o = gt2_options::default();
                song_ext_get_options(song.ptr(), &mut o);
                u32::from(o.multispeed.max(1))
            };
            let blocks = (BUDGET_CALLS * SAMPLES_A_CALL as u32 / ms / HALF_FRAMES as u32) + 8;
            bench(&build, song, *sub, blocks, kind)
        });
        songs
            .iter()
            .zip(&runs)
            .filter(|(_, b)| b.error == 0)
            .map(|((name, ..), b)| (*b.blocks.iter().max().unwrap(), name.clone()))
            .max()
            .unwrap()
    };
    let plain = worst(BENCH_NAME_CELLS);
    let punched = worst(BENCH_PUNCH);
    let per_sample = |w: u64| w as f64 / HALF_FRAMES as f64;
    println!(
        "the player's worst block with 8 cell edits: {:.1} a sample ({}); every player pad held \
         (a beat of 24 calls looping): {:.1} ({}); budget {PLAYER_WORST_BLOCK}",
        per_sample(plain.0),
        plain.1,
        per_sample(punched.0),
        punched.1
    );
    assert!(
        per_sample(punched.0) <= PLAYER_WORST_BLOCK,
        "PUNCH's pads put the player's worst block at {:.1} a sample in {}",
        per_sample(punched.0),
        punched.1
    );
}

#[test]
fn edits_while_playing_are_bit_exact_with_the_host() {
    let Some((_, fw)) = build_and_firmware("the song edit test") else {
        return;
    };
    let hook = fw.symbol("song_test_hook");
    const EDITS_AT_MS: u64 = 2_000 + PRESS_MS;
    let note = |semitone: u8, instrument: u8| [GT2_FIRSTNOTE as u8 + semitone, instrument, 0, 0];
    let reqs: [(u32, u32, u32, [u8; 4]); 4] = [
        (SONG_HOOK_WRITE_ROW, 4, 2, note(A4, 2)),
        (SONG_HOOK_INSERT_ROW, 8, 3, [0; 4]),
        (SONG_HOOK_WRITE_ROW, 0, 5, note(A1, 1)),
        (SONG_HOOK_DELETE_ROW, 9, 1, [0; 4]),
    ];
    let p = play(&fw, None, 6_000, |m, ms| {
        if ms == EDITS_AT_MS {
            for (i, &(op, a, b, cell)) in reqs.iter().enumerate() {
                let r = hook + SONG_HOOK_REQUEST_BYTES * i as u32;
                m.soc.write32(r + SONG_HOOK_A, a);
                m.soc.write32(r + SONG_HOOK_B, b);
                for (k, &c) in cell.iter().enumerate() {
                    m.soc.write8(r + SONG_HOOK_CELL + k as u32, c);
                }
                m.soc.write32(r, op);
            }
        }
    });
    assert_eq!(
        p.command_blocks.len(),
        1 + reqs.len(),
        "{:?}",
        p.command_blocks
    );
    assert_eq!(p.command_blocks[0], p.play_block);
    let prims: Vec<(usize, SongPrim)> = reqs
        .iter()
        .zip(&p.command_blocks[1..])
        .map(|(&(op, a, b, cell), &block)| {
            let f: SongPrim = Box::new(move |s, e| unsafe {
                match op {
                    SONG_HOOK_WRITE_ROW => gt2_set_row(s, a, b, cell.as_ptr(), e),
                    SONG_HOOK_INSERT_ROW => gt2_pattern_insert_row(s, a, b, e),
                    _ => gt2_pattern_delete_row(s, a, b, e),
                }
            });
            (block, f)
        })
        .collect();
    let song = demo();
    let r = matches(&p, |frames, rewrite| {
        render_host_song(
            frames,
            &SongPlay {
                edits: &prims,
                ..plain_play(&song, p.play_block, p.b_use, rewrite)
            },
        )
    });
    println!(
        "edits applied at blocks {:?}: {r:?}",
        &p.command_blocks[1..]
    );
    assert!(
        r.is_ok(),
        "the edited song differs from the host's: closest {r:?} LSB"
    );
}

#[test]
fn multispeed_8_is_refused_with_its_toast() {
    let Some((_, fw)) = build_and_firmware("the song refusal test") else {
        return;
    };
    let mut o = sidou_tests::player::default_options();
    o.multispeed = 8;
    let song = device_song(&song_embed::sng(), Some(&o));
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    inject(&mut m, &fw, &song);
    press_up_at_once(&mut m, PLAY);
    m.run_ms(200);
    let toast = fw.symbol("ui") + ilp32::screen::toast as u32;
    let text: String = (0..SCREEN_TOAST_CHARS)
        .map(|i| m.soc.read8(toast + i) as char)
        .take_while(|&c| c != '\0')
        .collect();
    assert_eq!(text, "SNG: MULTISPEED 8 (MAX 4)");
    assert_eq!(
        field32(&mut m, &fw, ilp32::song_ctl::play_block),
        0,
        "nothing played"
    );
}

#[test]
fn play_again_stops_the_song_releases_every_voice_and_hands_chip_a_back() {
    let Some((_, fw)) = build_and_firmware("the song stop test") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    press_up_at_once(&mut m, PLAY);
    m.run_ms(3_000);
    press_up_at_once(&mut m, PLAY);
    m.run_ms(100);
    let chip = rendered_sid(&mut m, &fw, 0);
    for v in 0..3u32 {
        let env = chip + (ilp32::sid::env + v as usize * ilp32::sid_env::SIZE) as u32;
        assert_eq!(
            m.soc.read8(env + ilp32::sid_env::gate as u32),
            0,
            "voice {v}'s gate"
        );
    }
    assert_eq!(
        field32(&mut m, &fw, ilp32::song_ctl::handed_back),
        1,
        "chip A handed back"
    );
    assert_eq!(
        m.soc
            .read8(transport(&fw) + ilp32::song_ctl::isr_playing as u32),
        0
    );
}

#[test]
fn the_analysis_runs_in_slices_within_the_poll_allowance() {
    let Some((_, fw)) = build_and_firmware("the song pass test") else {
        return;
    };
    let (name, sng) = gt2_ref::examples()
        .into_iter()
        .max_by_key(|(_, s)| s.len())
        .unwrap();
    let song = device_song(&sng, None);
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    inject(&mut m, &fw, &song);
    m.watch_calls(fw.symbol("song_ctl_poll"));
    m.watch_passes(fw.symbol("midi_drain"), fw.symbol("midi_service"));
    let blocks0 = field32(&mut m, &fw, ilp32::song_ctl::blocks);
    press_up_at_once(&mut m, PLAY);
    m.run_ms(1_000);
    let play_block = field32(&mut m, &fw, ilp32::song_ctl::play_block);
    assert!(play_block > 0, "{name} never played");
    let slice = m.watched_calls.iter().copied().max().unwrap();
    let pass = m.passes.iter().copied().max().unwrap();
    let delay = play_block - blocks0;
    println!(
        "{name} ({} bytes): the worst song_ctl_poll {slice} instructions (slice budget \
         {SONG_SLICE_INSTRUCTIONS}), the worst pass {pass} ({POLL_INSTRUCTIONS}); PLAY's press \
         to the play: {delay} blocks ({:.0} ms), {} slices",
        sng.len(),
        f64::from(delay) * HALF_FRAMES as f64 * 1000.0 / FS,
        field32(&mut m, &fw, ilp32::song_ctl::slices)
    );
    assert_within_budget("song_ctl_poll", slice, u64::from(SONG_SLICE_INSTRUCTIONS));
    assert_within_budget("the busiest pass", pass, POLL_INSTRUCTIONS);
}

#[test]
fn a_locked_cutoff_plays_a_darker_bar_bit_exact_with_the_host() {
    let Some((_, fw)) = build_and_firmware("the song lock test") else {
        return;
    };
    const LOW_CUTOFF: u32 = 40;
    let mut song = demo();
    for row in 0..BAR_ROWS {
        assert_eq!(
            unsafe {
                song_lock_put(
                    song.ptr_mut(),
                    LEAD_FIRST_BAR_PATTERN,
                    row,
                    SONG_LOCK_CUTOFF,
                    LOW_CUTOFF,
                )
            },
            0
        );
    }
    let p = check_song("sidou-loop locked", &fw, Some(&song));
    assert_the_locked_bar_is_darker_and_the_next_as_it_was(&p, &song, &demo());
}

fn chip_a_voice(m: &mut Machine, fw: &Firmware, v: usize) -> (u32, u8, u8) {
    let chip = rendered_sid(m, fw, 0);
    let o = chip + (ilp32::sid::osc + v * ilp32::sid_osc::SIZE) as u32;
    let e = chip + (ilp32::sid::env + v * ilp32::sid_env::SIZE) as u32;
    (
        m.soc.read32(o + ilp32::sid_osc::freq as u32),
        m.soc.read8(o + ilp32::sid_osc::control as u32),
        m.soc.read8(e + ilp32::sid_env::gate as u32),
    )
}

#[test]
fn glo_and_the_first_key_mute_voice_1_within_a_frame_and_again_give_it_back() {
    let Some((_, fw)) = build_and_firmware("the song mute test") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    press_up_at_once(&mut m, PLAY);
    m.run_ms(2_000);
    let t = transport(&fw);
    let mut before = std::collections::HashSet::new();
    for _ in 0..100 {
        m.run_ms(20);
        before.insert(chip_a_voice(&mut m, &fw, 0).0);
    }
    assert!(before.len() > 2, "voice 1 plays: {before:?}");
    holding(&mut m, GLO, |m| {
        m.key(KEY0, true);
        let from = m.ms();
        while m.soc.read8(t + ilp32::song_ctl::mute as u32) != 1 {
            m.run_ms(1);
            assert!(
                m.ms() - from <= UI_FRAME_MS,
                "the mute took more than a frame"
            );
        }
        println!(
            "the mute reached the interrupt {} ms after the key",
            m.ms() - from
        );
        m.key(KEY0, false);
    });
    m.run_ms(UI_FRAME_MS);
    let held = chip_a_voice(&mut m, &fw, 0);
    assert_eq!(held.2, 0, "voice 1's gate off");
    let mut others = std::collections::HashSet::new();
    for _ in 0..150 {
        m.run_ms(20);
        assert_eq!(
            chip_a_voice(&mut m, &fw, 0),
            held,
            "voice 1 was written while muted"
        );
        others.insert((
            chip_a_voice(&mut m, &fw, 1).0,
            chip_a_voice(&mut m, &fw, 2).0,
        ));
    }
    assert!(others.len() > 2, "voices 2 and 3 play on");
    chord(&mut m, GLO, KEY0);
    let mut after = std::collections::HashSet::new();
    for _ in 0..100 {
        m.run_ms(20);
        after.insert(chip_a_voice(&mut m, &fw, 0).0);
    }
    assert_eq!(m.soc.read8(t + ilp32::song_ctl::mute as u32), 0);
    assert!(after.len() > 2, "voice 1 plays again: {after:?}");
}

#[test]
fn keys_a_over_a_playing_song_keeps_every_midi_notes_pitch_and_gate() {
    let Some((_, fw)) = build_and_firmware("the KEYS A song test") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    let l = ui_live(&mut m, &fw);
    m.soc
        .write8(l + ilp32::live::keys_mode as u32, LIVE_KEYS_A as u8);
    m.run_ms(100);
    press_up_at_once(&mut m, PLAY);
    m.run_ms(2_000);
    let t = transport(&fw);
    assert_eq!(m.soc.read8(t + ilp32::song_ctl::isr_playing as u32), 1);
    assert_eq!(
        m.soc.read8(l + ilp32::live::keys_chip as u32),
        0,
        "KEYS A: the keys stay on chip A"
    );
    let gated = |m: &mut Machine, v: usize| {
        let at = l + (ilp32::live::voice + v * ilp32::live_voice::SIZE) as u32;
        (
            m.soc.read8(at + ilp32::live_voice::gate as u32),
            u32::from(m.soc.read16(at + ilp32::live_voice::freq_out as u32)),
        )
    };
    let step = m.soc.periph.cycle_of_ms(1) / 7;
    let mut overwritten = Vec::new();
    for i in 0..60u64 {
        let note = 48 + (i % 24) as u8;
        m.midi(&[0x90, note, 100]);
        let from = m.ms();
        let v = loop {
            if let Some(v) = (0..3).find(|&v| gated(&mut m, v).0 == 1) {
                break v;
            }
            assert!(m.ms() - from < 30, "attempt {i}: the note took no voice");
            m.run_ms(1);
        };
        let mut held = 0;
        for ms in 0..60 {
            let (gate, freq) = gated(&mut m, v);
            let (f, control, env) = chip_a_voice(&mut m, &fw, v);
            let keys = gate == 1 && f == freq && control & 1 == 1 && env == 1;
            if keys {
                held += 1;
            } else if held > 0 || ms >= 30 {
                overwritten.push((i, v, held, freq, f, control, env));
                break;
            }
            m.run_ms(1);
        }
        m.midi(&[0x80, note, 0]);
        m.run_ms(30 + i % 20);
        m.run_cycles(step * (i % 7));
    }
    assert!(
        overwritten.is_empty(),
        "the song wrote over the keys' note (attempt, voice, ms it held, the keys' freq, \
         chip A's freq, control, envelope gate): {overwritten:?}"
    );
    let mut heard = std::collections::HashSet::new();
    for _ in 0..100 {
        m.run_ms(20);
        heard.insert(chip_a_voice(&mut m, &fw, 0).0);
    }
    assert!(heard.len() > 2, "voice 1 plays the song again: {heard:?}");
}

#[test]
fn a_key_in_tracker_auditions_on_chip_a_with_the_song_stopped_and_hands_chip_a_back() {
    let Some((_, fw)) = build_and_firmware("the song audition test") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    press(&mut m, SEQ);
    press(&mut m, SEQ);
    m.run_ms(500);
    let t = transport(&fw);
    let from = m.ms();
    m.key(A4_KEY, true);
    while chip_a_voice(&mut m, &fw, 0).2 == 0 {
        m.run_ms(1);
        assert!(m.ms() - from <= 400, "the audition did not sound");
    }
    println!("the audition sounds {} ms after the key", m.ms() - from);
    assert_eq!(m.soc.read8(t + ilp32::song_ctl::isr_playing as u32), 0);
    assert_eq!(m.soc.read8(t + ilp32::song_ctl::audition as u32), 1);
    let note = chip_a_voice(&mut m, &fw, 0).0;
    m.run_ms(300);
    assert_ne!(chip_a_voice(&mut m, &fw, 0).0, 0, "at {note}");
    for v in 1..3 {
        assert_eq!(chip_a_voice(&mut m, &fw, v).2, 0, "voice {} silent", v + 1);
    }
    m.key(A4_KEY, false);
    m.run_ms(100);
    assert_eq!(chip_a_voice(&mut m, &fw, 0).2, 0, "released");
    assert_eq!(field32(&mut m, &fw, ilp32::song_ctl::handed_back), 0);
    m.run_ms(2_500);
    assert_eq!(
        m.soc.read8(t + ilp32::song_ctl::audition as u32),
        0,
        "the audition ended"
    );
    assert_eq!(
        field32(&mut m, &fw, ilp32::song_ctl::handed_back),
        1,
        "chip A back to the keys"
    );
}

#[test]
fn master_scales_a_playing_song_and_full_master_leaves_it_alone() {
    let Some((_, fw)) = build_and_firmware("the MASTER song test") else {
        return;
    };
    let s = demo();
    let peak = |a: &[i16]| a.iter().map(|&v| i32::from(v).abs()).max().unwrap_or(0);
    let mut full_peak = 0;
    const FULL_MASTER: u16 = 1023;
    for pot in [FULL_MASTER, 256, 64] {
        let p = play_at_pot(&fw, Some(pot), None, PLAY_MS, |_| {}, |_, _| {});
        let r = matches(&p, |frames, rewrite| {
            render_host_song_master(frames, &plain_play(&s, p.play_block, p.b_use, rewrite), pot)
        });
        let loudest = peak(&p.audio);
        println!("MASTER {pot}: peak {loudest}: {r:?}");
        assert!(
            r.is_ok(),
            "pot {pot}: the firmware differs from the host: {r:?}"
        );
        if pot == FULL_MASTER {
            full_peak = loudest;
            assert!(
                full_peak > AUDIBLE_PEAK,
                "the song is silent: the scaling would be vacuous"
            );
        } else {
            let gain = unsafe { master_gain_of(u32::from(pot), LIVE_MASTER_MAX) };
            let want = f64::from(full_peak) * f64::from(gain) / f64::from(MASTER_UNITY);
            assert!(
                (f64::from(loudest) - want).abs() <= want * 0.02 + 2.0,
                "pot {pot}: peak {loudest}, wanted {want:.0} of {full_peak}"
            );
        }
    }
}

#[test]
fn rec_records_a_timed_key_script_on_the_expected_rows_and_plays_back_bit_exact() {
    let Some((_, fw)) = build_and_firmware("the REC recording test") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    let mut expected = demo();
    let pattern = first_pattern_of_voice(&expected, 0);
    let t = transport(&fw);
    press(&mut m, SEQ);
    m.run_ms(300);
    press(&mut m, SEQ);
    m.run_ms(500);
    press(&mut m, REC);
    m.run_ms(100);
    press_up_at_once(&mut m, PLAY);
    let calls = |m: &mut Machine| m.soc.read32(t + ilp32::song_ctl::calls as u32);
    let row_of = |m: &mut Machine| m.soc.read8(t + ilp32::song_ctl::row_row as u32);
    let from = m.ms();
    let first = row_of(&mut m);
    while row_of(&mut m) == first {
        m.run_ms(1);
        assert!(m.ms() - from < 3_000, "the song never started");
    }
    let (first_row_call, row0) = (calls(&mut m) - 1, u32::from(row_of(&mut m)));
    const HALF_A_CALL_MS: u64 = 10;
    const ROWS_BETWEEN_KEYS: u32 = 3;
    let call_in_row_and_key: [(u32, u8); 4] = [(1, 16), (4, 18), (5, 20), (0, 23)];
    let mut landed_rows_and_keys: Vec<(u32, u8)> = Vec::new();
    let mut knob_rows: Vec<u32> = Vec::new();
    let mut key_row = row0 + 2;
    for (i, &(call_in_row, key)) in call_in_row_and_key.iter().enumerate() {
        let want = first_row_call + CALLS_A_ROW as u32 * (key_row - row0) + call_in_row;
        let from = m.ms();
        loop {
            let n = calls(&mut m).wrapping_sub(1);
            if n == want {
                break;
            }
            assert!(n < want, "missed call {want}: at {n}");
            m.run_ms(1);
            assert!(m.ms() - from < 6_000, "call {want} never came");
        }
        m.run_ms(HALF_A_CALL_MS);
        let row_now = u32::from(row_of(&mut m));
        assert_eq!(row_now, key_row, "voice 1's row at call {want}");
        press_up_at_once(&mut m, KEY0 + key);
        let past_halfway = call_in_row >= CALLS_A_ROW as u32 / 2;
        landed_rows_and_keys.push((key_row + u32::from(past_halfway), key));
        let turns_k1_after = i == 1 || i == 3;
        if turns_k1_after {
            m.run_ms(20);
            let r = u32::from(row_of(&mut m));
            m.turn(K1, if i == 1 { 2 } else { 1 });
            knob_rows.push(r);
        }
        key_row += ROWS_BETWEEN_KEYS;
    }
    m.run_ms(400);
    press_up_at_once(&mut m, PLAY);
    m.run_ms(500);
    for &(row, key) in &landed_rows_and_keys {
        let mut cell = cell_of(&expected, pattern, row);
        cell[0] = key_note(key);
        cell[1] = 1;
        set_cell(&mut expected, pattern, row, cell);
    }
    let actual = region_song(&mut m, &fw);
    assert_eq!(
        actual.write(false),
        expected.write(false),
        "the keys, timed, wrote the expected rows ({landed_rows_and_keys:?})"
    );
    let mut recs = vec![song_lock::default(); SONG_LOCKS_MAX as usize];
    let n = unsafe { song_ext_get_locks(actual.ptr(), recs.as_mut_ptr(), SONG_LOCKS_MAX) } as usize;
    let got: Vec<(u32, u32, u32)> = recs[..n]
        .iter()
        .map(|l| (u32::from(l.pattern), u32::from(l.row), u32::from(l.param)))
        .collect();
    let want_rows: Vec<(u32, u32, u32)> = knob_rows
        .iter()
        .map(|&r| (pattern, r, SONG_LOCK_CUTOFF))
        .collect();
    assert_eq!(
        got, want_rows,
        "cutoff locks on the rows the knob was turned in"
    );
    assert_eq!(
        u32::from(recs[1].value),
        u32::from(recs[0].value) + u32::from(CUTOFF_DETENT),
        "K1's detents are 32 apart"
    );
    adopt_the_auditions_setup_chunks(&actual, &mut expected);
    for l in &recs[..n] {
        assert_eq!(
            unsafe {
                song_lock_put(
                    expected.ptr_mut(),
                    u32::from(l.pattern),
                    u32::from(l.row),
                    u32::from(l.param),
                    u32::from(l.value),
                )
            },
            0
        );
    }
    assert_eq!(
        actual.write(true),
        expected.write(true),
        "the recording is the expected song, locks included"
    );
    check_song("REC-recorded pattern", &fw, Some(&actual));
}

#[test]
fn the_play_led_is_dim_between_beats_and_lit_on_each_beat() {
    let Some((_, fw)) = build_and_firmware("the PLAY LED test") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    m.run_ms(100);
    m.soc.periph.led_take();
    m.run_ms(100);
    assert_eq!(
        m.soc.periph.led_take()[usize::from(PLAY)],
        0.0,
        "stopped: dark"
    );
    press_up_at_once(&mut m, PLAY);
    m.run_ms(1500);
    m.soc.periph.led_take();
    let mut levels = Vec::new();
    for _ in 0..400 {
        m.run_ms(10);
        levels.push(m.soc.periph.led_take()[usize::from(PLAY)]);
    }
    let max = levels.iter().copied().fold(0.0f32, f32::max);
    let min = levels.iter().copied().fold(f32::MAX, f32::min);
    let lit = levels.iter().filter(|&&v| v > max / 2.0).count();
    println!("PLAY's LED over 4 s: min {min:e}, max {max:e}, {lit} of 400 windows lit");
    assert!(min > 0.0, "dim between the beats, not dark");
    assert!(max > 5.0 * min, "lit on a beat: {max} against dim {min}");
    assert!(
        (40..=200).contains(&lit),
        "lit for about a quarter of the time: {lit} windows of 400"
    );
}

fn kit_digi_song(every_row: bool) -> Song {
    let kit = |d: u32| unsafe {
        std::mem::transmute::<gt2_kit_drum, [u8; 25]>(gt2_kit_instr[d as usize])
    };
    let mut s = SngSpec::new();
    s.instr = (0..GT2_KIT_DRUMS).map(kit).collect();
    let mut dg = kit(GT2_KIT_KICK);
    dg[GT2_INS_NAME as usize..].fill(0);
    dg[GT2_INS_NAME as usize..][..7].copy_from_slice(b"DG KICK");
    s.instr.push(dg);
    let (wave, pulse) = unsafe {
        (
            (&raw const gt2_kit_wave).read(),
            (&raw const gt2_kit_pulse).read(),
        )
    };
    s.tables = vec![
        wave[0]
            .iter()
            .copied()
            .zip(wave[1].iter().copied())
            .collect(),
        pulse[0]
            .iter()
            .copied()
            .zip(pulse[1].iter().copied())
            .collect(),
        vec![],
        vec![],
    ];
    let r = [GT2_REST as u8, 0, 0, 0];
    let note = |i: u8| [GT2_FIRSTNOTE as u8 + C3, i, 0, 0];
    let kit_instrument = |drum: u32| drum as u8 + 1;
    let mut v1 = vec![r; 16];
    let mut v2 = vec![r; 16];
    let mut v3 = vec![r; 16];
    for k in 0..16 {
        if every_row || k % 4 == 0 {
            v1[k] = note(DIGI_KICK_INSTRUMENT);
        }
        v3[k] = note(kit_instrument(if k == 14 {
            GT2_KIT_OPEN_HAT
        } else {
            GT2_KIT_CLOSED_HAT
        }));
    }
    v2[4] = note(kit_instrument(GT2_KIT_SNARE));
    v2[12] = note(kit_instrument(GT2_KIT_SNARE));
    v2[10] = note(kit_instrument(GT2_KIT_CLAP));
    s.patterns = vec![
        (v1, [0xff, 0, 0, 0]),
        (v2, [0xff, 0, 0, 0]),
        (v3, [0xff, 0, 0, 0]),
    ];
    let mut song = device_song(&s.encode(), None);
    assert_eq!(
        song.ext_set(
            sidou_tests::song::tag(b"DIGI"),
            &[1, 1, DIGI_KICK_INSTRUMENT, SONG_DIGI_KICK as u8]
        ),
        0
    );
    song
}

#[test]
fn the_drum_kit_and_a_digi_drum_play_bit_exact_with_the_host() {
    let Some((_, fw)) = build_and_firmware("the drum kit test") else {
        return;
    };
    check_song("kit and digi", &fw, Some(&kit_digi_song(false)));
}

#[test]
fn a_playing_digi_drum_costs_the_interrupt_within_digi_per_sample() {
    let Some((_, fw)) = build_and_firmware("the digi cost test") else {
        return;
    };
    let range = fw.function_range("song_ctl_block_end");
    let mut window = None;
    let song = kit_digi_song(true);
    play_after(
        &fw,
        Some(&song),
        3000,
        |_| {},
        |m, elapsed| {
            if elapsed == 1000 + PRESS_MS {
                m.watch_alnk_pcs(range.clone());
                m.alnk_pcs_inside = 0;
                window = Some((m.alnk_blocks.len(), 0));
            } else if elapsed == 2000 + PRESS_MS {
                let (from, _) = window.unwrap();
                window = Some((from, m.alnk_blocks.len()));
                let n = (m.alnk_blocks.len() - from) as f64 * HALF_FRAMES as f64;
                let digi = m.alnk_pcs_inside as f64 / n;
                println!(
                    "{}",
                    serde_json::json!({ "digi_instructions_per_sample": digi })
                );
                assert!(digi > 3.0, "no digi played: {digi:.2} a sample");
                assert_within_budget("the digi drums a sample", digi, DIGI_PER_SAMPLE);
            }
        },
    );
    assert!(
        matches!(window, Some((_, to)) if to > 0),
        "the window never closed"
    );
}

fn draft_of(m: &mut Machine, fw: &Firmware) -> (u8, u8, u8) {
    let d = transport(fw) + ilp32::song_ctl::draft as u32;
    (
        m.soc.read8(d + ilp32::gt2_draft::channel as u32),
        m.soc.read8(d + ilp32::gt2_draft::first as u32),
        m.soc.read8(d + ilp32::gt2_draft::len as u32),
    )
}

fn freqs_for(m: &mut Machine, fw: &Firmware, ms: u64) -> Vec<u32> {
    (0..ms / 5)
        .map(|_| {
            m.run_ms(5);
            chip_a_voice(m, fw, 0).0
        })
        .collect()
}

#[test]
fn the_arp_helpers_draft_plays_on_chip_a_before_save_and_home_takes_it_off_unwritten() {
    let Some((_, fw)) = build_and_firmware("the ARP helper's audition") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    open_song_pages(&mut m, PAGES_TO_TABLE, 300);
    assert_eq!(top_view(&mut m, &fw), fw.symbol("song_pages_table_view"));
    let region = fw.symbol("__song_region");
    let before: Vec<u8> = (0..SONG_REGION_BYTES)
        .map(|i| m.soc.read8(region + i))
        .collect();
    press(&mut m, ARP);
    m.run_ms(200);
    assert_eq!(
        draft_of(&mut m, &fw),
        (0, 1, 2),
        "the draft on voice 1 from row 01"
    );
    let (two_steps, to_step_2, an_octave, looping_at_step_1) = (1, 1, 1, 1);
    m.turn(ALGORITHM, two_steps);
    m.run_ms(100);
    m.turn(SELECT, to_step_2);
    m.run_ms(100);
    m.turn(K1, an_octave);
    m.run_ms(100);
    m.turn(K4, looping_at_step_1);
    m.run_ms(200);
    assert_eq!(draft_of(&mut m, &fw), (0, 1, 3), "each change heard");
    m.key(KEY0 + 12, true);
    m.run_ms(200);
    let f = freqs_for(&mut m, &fw, 400);
    let mut pitches: Vec<u32> = f.clone();
    pitches.sort_unstable();
    pitches.dedup();
    println!("the draft's pitches {pitches:?}");
    assert_eq!(pitches.len(), 2, "two steps: {f:?}");
    let ratio = f64::from(pitches[1]) / f64::from(pitches[0]);
    assert!(
        (ratio - 2.0).abs() < 0.02,
        "an octave over the lowest: {ratio}"
    );
    let a_semitone = 1;
    m.turn(K2, a_semitone);
    m.run_ms(100);
    let g = freqs_for(&mut m, &fw, 400);
    let top = *g.iter().max().unwrap();
    let up = f64::from(top) / f64::from(pitches[1]);
    assert!(
        (up - 2f64.powf(1.0 / 12.0)).abs() < 0.01,
        "a semitone up at once: {g:?}"
    );
    m.key(KEY0 + 12, false);
    m.run_ms(200);
    press(&mut m, HOME);
    m.run_ms(200);
    assert_eq!(
        draft_of(&mut m, &fw).0,
        GT2_DRAFT_OFF as u8,
        "HOME takes it off"
    );
    let after: Vec<u8> = (0..SONG_REGION_BYTES)
        .map(|i| m.soc.read8(region + i))
        .collect();
    assert!(before == after, "nothing written");
}

fn sustained_saw_song() -> SngSpec {
    let mut spec = SngSpec::new();
    let mut saw = [0; 25];
    saw[GT2_INS_AD as usize] = 0x70;
    saw[GT2_INS_SR as usize] = 0x84;
    saw[GT2_INS_WAVE as usize] = 1;
    saw[GT2_INS_FIRSTWAVE as usize] = 0x21;
    spec.instr.push(saw);
    spec.tables[0] = vec![(0x21, 0), (0xff, 0)];
    spec.patterns[0].0[0] = [GT2_FIRSTNOTE as u8 + C3, 1, 0, 0];
    spec
}

#[test]
fn instr_presets_replays_a_held_key_with_the_new_instruments_attack() {
    let Some((_, fw)) = build_and_firmware("the held INSTR preview") else {
        return;
    };
    let mut spec = sustained_saw_song();
    let mut triangle = spec.instr[0];
    triangle[GT2_INS_AD as usize] = 0x90;
    triangle[GT2_INS_WAVE as usize] = 3;
    triangle[GT2_INS_FIRSTWAVE as usize] = 0x11;
    spec.instr.push(triangle);
    spec.tables[0].extend([(0x11, 0), (0xff, 0)]);
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    inject(&mut m, &fw, &device_song(&spec.encode(), None));
    open_song_pages(&mut m, PAGES_TO_INSTR, 300);

    holding(&mut m, A4_KEY, |m| {
        m.run_ms(350);
        let env = rendered_sid(m, &fw, 0) + ilp32::sid::env as u32;
        let level = |m: &mut Machine| m.soc.read8(env + ilp32::sid_env::counter as u32);
        let sustain = level(m);
        let (pitch, wave, gate) = chip_a_voice(m, &fw, 0);
        assert_eq!((wave, gate), (0x21, 1));
        assert!(sustain > 0);

        m.turn(PRESETS, 1);
        let mut released = false;
        let mut restarted = false;
        for _ in 0..800 {
            m.run_ms(1);
            let (freq, ctrl, gate) = chip_a_voice(m, &fw, 0);
            released |= gate == 0;
            if ctrl == 0x11 && gate == 1 {
                assert!(released, "the first instrument's gate went low");
                assert_eq!(freq, pitch, "the same key started the new instrument");
                assert_eq!(m.soc.read8(env + ilp32::sid_env::attack as u32), 9);
                assert!(level(m) < sustain, "the new attack starts below sustain");
                restarted = true;
                break;
            }
        }
        assert!(restarted, "PRESETS sounds an instrument unused by the song");
    });
    m.run_ms(100);
    assert_eq!(
        chip_a_voice(&mut m, &fw, 0).2,
        0,
        "the held key still releases it"
    );
    turn(&mut m, PRESETS, -1);
    m.run_ms(300);
    assert_eq!(
        chip_a_voice(&mut m, &fw, 0).2,
        0,
        "browsing without a key is silent"
    );
}

#[test]
fn presets_changes_the_wave_of_a_held_arp_draft_without_restarting_it() {
    let Some((_, fw)) = build_and_firmware("the ARP helper's waveform preview") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    inject(
        &mut m,
        &fw,
        &device_song(&sustained_saw_song().encode(), None),
    );
    open_song_pages(&mut m, PAGES_TO_TABLE, 300);
    press(&mut m, ARP);
    m.run_ms(200);
    turn(&mut m, ALGORITHM, 1);
    turn(&mut m, SELECT, 1);
    turn(&mut m, K1, 1);
    turn(&mut m, K3, 10);
    turn(&mut m, K4, 1);
    assert_eq!(
        draft_of(&mut m, &fw),
        (0, 1, 4),
        "delayed loop back to step 1"
    );

    holding(&mut m, A4_KEY, |m| {
        m.run_ms(350);
        let env = rendered_sid(m, &fw, 0) + ilp32::sid::env as u32;
        let level = |m: &mut Machine| m.soc.read8(env + ilp32::sid_env::counter as u32);
        let sustain = level(m);
        assert!(sustain > 0);
        let (original, control, gate) = chip_a_voice(m, &fw, 0);
        assert_eq!(
            (control, gate),
            (0x21, 1),
            "the octave step is sounding as SAW"
        );

        turn(m, PRESETS, -1);
        assert_eq!(chip_a_voice(m, &fw, 0), (original, 0x11, 1));
        assert_eq!(level(m), sustain, "the turn kept the envelope");

        let mut pitches = std::collections::BTreeSet::new();
        for _ in 0..100 {
            m.run_ms(5);
            let (freq, ctrl, gate) = chip_a_voice(m, &fw, 0);
            assert_eq!((ctrl, gate, level(m)), (0x11, 1, sustain));
            pitches.insert(freq);
        }
        assert_eq!(pitches.len(), 2, "the octave loop keeps running");
    });
    m.run_ms(100);
    assert_eq!(chip_a_voice(&mut m, &fw, 0).2, 0, "released");
}

#[test]
fn the_arp_helpers_hold_retunes_its_last_step_without_restarting_the_note() {
    let Some((_, fw)) = build_and_firmware("the ARP helper's HOLD preview") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    inject(
        &mut m,
        &fw,
        &device_song(&sustained_saw_song().encode(), None),
    );
    open_song_pages(&mut m, PAGES_TO_TABLE, 300);
    press(&mut m, ARP);
    m.run_ms(200);
    turn(&mut m, ALGORITHM, 1);
    turn(&mut m, SELECT, 1);
    turn(&mut m, K1, 1);
    turn(&mut m, K4, -1);
    assert_eq!(draft_of(&mut m, &fw), (0, 1, 3), "two steps, then HOLD");

    holding(&mut m, A4_KEY, |m| {
        m.run_ms(350);
        let env = rendered_sid(m, &fw, 0) + ilp32::sid::env as u32;
        let level = |m: &mut Machine| m.soc.read8(env + ilp32::sid_env::counter as u32);
        let sustain = level(m);
        let (original, wave, gate) = chip_a_voice(m, &fw, 0);
        assert_eq!(gate, 1);
        assert!(sustain > 0);
        let original_hz = pitch(&record(m, 100));
        assert!(
            (original_hz / 880.0 - 1.0).abs() < 0.01,
            "heard {original_hz} Hz"
        );

        let mut current = original;
        for (detents, semitones) in [(2, 2), (-2, 0)] {
            let ratio = 2f64.powf(f64::from(semitones) / 12.0);
            let want = (f64::from(original) * ratio).round() as u32;
            m.turn(K2, detents);
            for _ in 0..turn_time(detents) + 60 {
                m.run_ms(1);
                let (freq, ctrl, gate) = chip_a_voice(m, &fw, 0);
                assert_eq!((ctrl, gate, level(m)), (wave, 1, sustain));
                assert!(
                    freq >= current.min(want) - 2 && freq <= current.max(want) + 2,
                    "the arpeggio restarted: {freq} outside {current}..{want}"
                );
            }
            let freq = chip_a_voice(m, &fw, 0).0;
            assert!(
                freq.abs_diff(want) <= 2,
                "HOLD stayed at {freq}, expected {want}"
            );
            let heard = pitch(&record(m, 100));
            assert!(
                (heard / original_hz - ratio).abs() < 0.01,
                "heard {heard} Hz"
            );
            current = freq;
        }
        turn(m, SELECT, -1);
        turn(m, K2, 3);
        assert_eq!(chip_a_voice(m, &fw, 0), (current, wave, 1));
    });
    m.run_ms(100);
    assert_eq!(chip_a_voice(&mut m, &fw, 0).2, 0, "released");
}

#[test]
fn k4_resumes_a_held_arp_at_the_loop_step_without_retriggering() {
    let Some((_, fw)) = build_and_firmware("the ARP helper resuming from HOLD") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    inject(
        &mut m,
        &fw,
        &device_song(&sustained_saw_song().encode(), None),
    );
    open_song_pages(&mut m, PAGES_TO_TABLE, 300);
    turn(&mut m, SELECT, 3);
    press(&mut m, ARP);
    turn(&mut m, K4, -1);
    assert_eq!(draft_of(&mut m, &fw), (0, 4, 5), "four steps, then HOLD");

    holding(&mut m, A4_KEY, |m| {
        m.run_ms(350);
        let env = rendered_sid(m, &fw, 0) + ilp32::sid::env as u32;
        let level = |m: &mut Machine| m.soc.read8(env + ilp32::sid_env::counter as u32);
        let sustain = level(m);
        assert!(sustain > 0);
        let (held, wave, gate) = chip_a_voice(m, &fw, 0);
        assert_eq!(gate, 1);

        for (detents, wait_ms) in [(6, 1100), (-7, 300)] {
            turn(m, K3, detents);
            assert_eq!(chip_a_voice(m, &fw, 0), (held, wave, 1));
            m.turn(K4, 1);
            let mut heard = Vec::new();
            for elapsed in (0..wait_ms).step_by(2) {
                m.run_ms(2);
                let (freq, ctrl, gate) = chip_a_voice(m, &fw, 0);
                assert_eq!((ctrl, gate, level(m)), (wave, 1, sustain));
                if heard.is_empty() && freq == held {
                    continue;
                }
                if heard.is_empty() {
                    assert!(elapsed < 100, "resume waited through the old step");
                }
                if heard.last() != Some(&freq) {
                    heard.push(freq);
                }
                if heard.len() == 5 {
                    break;
                }
            }
            assert_eq!(heard.len(), 5, "the held arpeggio resumes and loops");
            for (freq, semitones) in heard.into_iter().zip([0, 4, 7, 12, 0]) {
                let expected = f64::from(held) * 2f64.powf(f64::from(semitones - 12) / 12.0);
                assert!(freq.abs_diff(expected.round() as u32) <= 2);
            }

            turn(m, K4, -1);
            m.run_ms(wait_ms);
            assert_eq!(chip_a_voice(m, &fw, 0), (held, wave, 1));
            assert_eq!(level(m), sustain);
        }
    });
    m.run_ms(100);
    assert_eq!(chip_a_voice(&mut m, &fw, 0).2, 0, "released");
}

#[test]
fn presets_retunes_a_held_step_without_restarting_its_envelope() {
    let Some((_, fw)) = build_and_firmware("the held STEP pitch preview") else {
        return;
    };
    let spec = sustained_saw_song();
    let song = device_song(&spec.encode(), None);

    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    inject(&mut m, &fw, &song);
    press(&mut m, SEQ);
    m.run_ms(200);
    holding(&mut m, KEY0, |m| {
        m.run_ms(350);
        let env = rendered_sid(m, &fw, 0) + ilp32::sid::env as u32;
        let level = |m: &mut Machine| m.soc.read8(env + ilp32::sid_env::counter as u32);
        let sustain = level(m);
        assert!(sustain > 0);
        let (original, wave, gate) = chip_a_voice(m, &fw, 0);
        assert_eq!(gate, 1);
        let original_hz = pitch(&record(m, 100));
        assert!(original_hz > 100.0);

        for (detents, semitones) in [(1, 1), (11, 12), (-12, 0)] {
            let ratio = 2f64.powf(f64::from(semitones) / 12.0);
            m.turn(PRESETS, detents);
            let mut settled = false;
            for _ in 0..turn_time(detents) + 40 {
                m.run_ms(1);
                let (freq, ctrl, gate) = chip_a_voice(m, &fw, 0);
                assert_eq!((ctrl, gate, level(m)), (wave, 1, sustain));
                settled |= (f64::from(freq) / f64::from(original) - ratio).abs() < 0.005;
            }
            assert!(settled, "the held oscillator did not retune to {ratio}x");
            let heard = pitch(&record(m, 100));
            assert!(
                (heard / original_hz - ratio).abs() < 0.01,
                "heard {heard} Hz"
            );
            assert_eq!(
                cell_of(&region_song(m, &fw), 0, 0)[0],
                GT2_FIRSTNOTE as u8 + C3 + semitones as u8
            );
        }
    });
    m.run_ms(100);
    assert_eq!(chip_a_voice(&mut m, &fw, 0).2, 0, "released");
    assert_eq!(
        cell_of(&region_song(&mut m, &fw), 0, 0),
        spec.patterns[0].0[0]
    );
}

#[test]
fn the_step_waveform_set_is_heard_while_held_and_when_auditioned_again() {
    let Some((_, fw)) = build_and_firmware("the held STEP waveform preview") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    inject(
        &mut m,
        &fw,
        &device_song(&sustained_saw_song().encode(), None),
    );
    press(&mut m, SEQ);
    m.run_ms(200);
    const WAVE_MASK: u8 = 0xf0;
    const SAW: u8 = 0x20;

    holding(&mut m, KEY0, |m| {
        m.run_ms(350);
        let env = rendered_sid(m, &fw, 0) + ilp32::sid::env as u32;
        let level = |m: &mut Machine| m.soc.read8(env + ilp32::sid_env::counter as u32);
        let sustain = level(m);
        let (pitch, control, gate) = chip_a_voice(m, &fw, 0);
        assert_eq!((control & WAVE_MASK, gate), (SAW, 1));
        assert!(sustain > 0);

        for wave in [0x10, SAW, 0x40, 0x80] {
            m.turn(K4, 1);
            for _ in 0..turn_time(1) + 60 {
                m.run_ms(1);
                let (freq, _, gate) = chip_a_voice(m, &fw, 0);
                assert_eq!((freq, gate, level(m)), (pitch, 1, sustain));
            }
            assert_eq!(chip_a_voice(m, &fw, 0).1 & WAVE_MASK, wave);
            assert_eq!(cell_of(&region_song(m, &fw), 0, 0)[2..], [7, wave | 1]);
        }
    });
    m.run_ms(100);
    assert_eq!(chip_a_voice(&mut m, &fw, 0).2, 0, "released");

    holding(&mut m, KEY0 + 1, |m| {
        m.run_ms(150);
        let (_, control, gate) = chip_a_voice(m, &fw, 0);
        assert_eq!(
            (control & WAVE_MASK, gate),
            (SAW, 1),
            "the next step uses its own wave"
        );
    });
    m.run_ms(100);

    holding(&mut m, KEY0, |m| {
        m.run_ms(150);
        let (_, control, gate) = chip_a_voice(m, &fw, 0);
        assert_eq!(
            (control & WAVE_MASK, gate),
            (0x80, 1),
            "the stored SET is heard on re-press"
        );
        turn(m, K4, -4);
        m.run_ms(100);
        let (_, control, gate) = chip_a_voice(m, &fw, 0);
        assert_eq!(
            (control & WAVE_MASK, gate),
            (SAW, 1),
            "OFF restores the instrument's wave"
        );
        assert_eq!(cell_of(&region_song(m, &fw), 0, 0)[2..], [0, 0]);
    });
}

#[test]
fn the_held_step_previews_accent_with_its_locks_and_releases_it() {
    let Some((_, fw)) = build_and_firmware("the held STEP accent preview") else {
        return;
    };
    let mut spec = sustained_saw_song();
    spec.instr[0][GT2_INS_FILTER as usize] = 1;
    spec.tables[2] = vec![(0x90, 0xf1), (0, 0x56), (0xff, 0)];
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    inject(&mut m, &fw, &device_song(&spec.encode(), None));
    press(&mut m, SEQ);
    m.run_ms(200);
    let settings = |m: &mut Machine| {
        let chip = rendered_sid(m, &fw, 0);
        let env = chip + ilp32::sid::env as u32;
        (
            m.soc.read32(chip + ilp32::sid::fc as u32),
            m.soc.read8(chip + ilp32::sid::res as u32),
            m.soc.read8(env + ilp32::sid_env::sustain as u32) & 15,
        )
    };
    let level = |m: &mut Machine| {
        let env = rendered_sid(m, &fw, 0) + ilp32::sid::env as u32;
        m.soc.read8(env + ilp32::sid_env::counter as u32)
    };
    let rms = |samples: &[f32]| {
        (samples.iter().map(|&x| x * x).sum::<f32>() / samples.len() as f32).sqrt()
    };
    let plain = (1056, 7, 8);
    let filter_accent = (1440, 11, 8);
    let full_accent = (1440, 11, 15);
    holding(&mut m, KEY0, |m| {
        m.run_ms(350);
        turn(m, K1, 1);
        turn(m, K2, -1);
        m.run_ms(100);
        assert_eq!(settings(m), plain);
        let voice = chip_a_voice(m, &fw, 0);
        assert_eq!(voice.2, 1);
        let baseline = rms(&record(m, 180));
        assert!(baseline > 32.0, "the filter fixture is audible");
        let sustain = level(m);
        assert!(sustain > 0);

        for expected in [filter_accent, plain, filter_accent] {
            for down in [true, false] {
                m.key(ENV, down);
                for _ in 0..50 {
                    m.run_ms(1);
                    assert_eq!(chip_a_voice(m, &fw, 0), voice);
                }
            }
            let sounding = rms(&record(m, 220));
            assert!(
                sounding > baseline * 0.15,
                "the preview faded out: RMS {baseline} to {sounding}"
            );
            assert_eq!(level(m), sustain, "the held envelope is still at sustain");
            assert_eq!(settings(m), expected);
        }
    });
    m.run_ms(100);
    assert_eq!(chip_a_voice(&mut m, &fw, 0).2, 0);
    assert_eq!(
        m.soc
            .read8(transport(&fw) + ilp32::song_ctl::lock_pin as u32),
        0
    );
    assert_ne!(settings(&mut m).0, filter_accent.0);

    holding(&mut m, KEY0, |m| {
        m.run_ms(350);
        assert_eq!(
            settings(m),
            full_accent,
            "an accented step starts at full sustain"
        );
        assert_eq!(level(m), 255);
        let baseline = rms(&record(m, 180));
        press(m, ENV);
        assert!(rms(&record(m, 220)) > baseline * 0.15);
        assert_eq!(settings(m), (plain.0, plain.1, 15));
        assert_eq!(
            level(m),
            255,
            "turning Accent off keeps this note's sustain"
        );
        assert_eq!(chip_a_voice(m, &fw, 0).2, 1);
    });
    m.run_ms(100);
    assert_eq!(chip_a_voice(&mut m, &fw, 0).2, 0);
    holding(&mut m, KEY0, |m| {
        m.run_ms(350);
        assert_eq!(settings(m), plain, "the next note starts unaccented");
        assert_eq!(level(m), 136);
        press(m, ENV);
    });
    m.run_ms(100);
    press(&mut m, PLAY);
    assert!(
        (0..160).any(|_| {
            m.run_ms(5);
            chip_a_voice(&mut m, &fw, 0).2 == 1 && settings(&mut m) == full_accent
        }),
        "song playback still applies the full accent"
    );
}

#[test]
fn a_held_step_sounds_its_cutoff_lock_on_chip_a_only_while_held() {
    let Some((_, fw)) = build_and_firmware("the held step's audition") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    press(&mut m, SEQ);
    m.run_ms(500);
    let t = transport(&fw);
    let pin = t + ilp32::song_ctl::lock_pin as u32;
    let chip_fc = |m: &mut Machine| {
        let chip = rendered_sid(m, &fw, 0);
        m.soc.read32(chip + ilp32::sid::fc as u32)
    };
    holding(&mut m, KEY0, |m| {
        m.turn(K1, CUTOFF_DOWN_TO_64);
        m.run_ms(300);
        assert_eq!(chip_fc(m), u32::from(CUTOFF_64), "the turn heard at once");
        assert_eq!(m.soc.read8(pin) & 1, 1, "pinned while held");
    });
    m.run_ms(300);
    assert_eq!(m.soc.read8(pin), 0, "let go");
    const AUDITION_ENDS_MS: u64 = 2500;
    m.run_ms(AUDITION_ENDS_MS);
    m.key(KEY0, true);
    m.run_ms(200);
    assert_eq!(
        chip_fc(&mut m),
        u32::from(CUTOFF_64),
        "held again: its lock"
    );
    m.key(KEY0, false);
    m.run_ms(300);
    assert_eq!(m.soc.read8(pin), 0);
    assert_ne!(
        chip_fc(&mut m),
        u32::from(CUTOFF_64),
        "the song's own cutoff after it"
    );
}

#[test]
fn the_arp_helper_on_an_empty_row_of_the_built_in_loop_does_not_crash() {
    let Some((_, fw)) = build_and_firmware("the ARP helper on a blank row") else {
        return;
    };
    let song = transport(&fw) + ilp32::song_ctl::song as u32;
    let wave = |m: &mut Machine, row: u32| {
        let base = m.soc.read32(song);
        (
            m.soc.read8(base + ilp32::gt2_song::ltable as u32 + row),
            m.soc.read8(base + ilp32::gt2_song::rtable as u32 + row),
        )
    };
    let mut probe = Machine::boot(&fw.image);
    run_past_boot(&mut probe, &fw);
    let used = (0..GT2_TABLE_ROWS)
        .rev()
        .find(|&r| wave(&mut probe, r) != (0, 0))
        .map_or(0, |r| r + 1);
    println!(
        "the built-in loop at {:#x}: wave rows 00..{used:02X} used",
        probe.soc.read32(song)
    );
    for row in [used, 0x80, 0xf5, 0xfe] {
        let mut m = Machine::boot(&fw.image);
        run_past_boot(&mut m, &fw);
        open_song_pages(&mut m, PAGES_TO_TABLE, 300);
        assert_eq!(top_view(&mut m, &fw), fw.symbol("song_pages_table_view"));
        const TABLE_PAGE: u32 = 8;
        for _ in 0..row / TABLE_PAGE {
            m.turn(SELECT, TABLE_PAGE as i32);
            m.run_ms(100);
        }
        m.turn(SELECT, (row % TABLE_PAGE) as i32);
        m.run_ms(200);
        assert_eq!(wave(&mut m, row), (0, 0), "row {row:02X} blank");
        press(&mut m, ARP);
        m.run_ms(1000);
        let d = draft_of(&mut m, &fw);
        println!("row {row:02X}: draft {d:?}");
        if row + 6 <= GT2_TABLE_ROWS {
            assert_eq!(
                d,
                (0, row as u8 + 1, 6),
                "row {row:02X}: the draft from its row"
            );
        }
        m.key(KEY0 + 12, true);
        m.run_ms(500);
        m.key(KEY0 + 12, false);
        m.run_ms(500);
        assert!(m.resets.is_empty(), "row {row:02X}: resets {:?}", m.resets);
        assert_eq!(top_view(&mut m, &fw), fw.symbol("song_pages_table_view"));
    }
}

const QUEUE_VOICE: usize = 0;
const QUEUE_BAR_ROWS: u8 = 16;
const QUEUE_PRESS_ROW: u8 = 4;
const QUEUE_WATCH_MS: u64 = 12_000;
const QUEUE_COMPARED_CALLS: u32 = 200;
const QUEUE_CHANNEL_BYTES: usize = 3 * ilp32::gt2_channel::SIZE;
const ORDER_PAGES: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
struct RowStart {
    call: u32,
    order_pos: u8,
    row: u8,
}

struct EventTail {
    tail: u32,
    rows: Vec<RowStart>,
}

impl EventTail {
    fn new(m: &mut Machine, fw: &Firmware) -> Self {
        let tail = field32(m, fw, ilp32::song_ctl::ev_head);
        EventTail {
            tail,
            rows: Vec::new(),
        }
    }

    fn read(&mut self, m: &mut Machine, fw: &Firmware) {
        let head = field32(m, fw, ilp32::song_ctl::ev_head);
        assert!(
            head.wrapping_sub(self.tail) <= SONG_EVENT_RING,
            "the event ring wrapped before the test read it"
        );
        let ring = transport(fw) + ilp32::song_ctl::ev as u32;
        while self.tail != head {
            let e = ring + (self.tail % SONG_EVENT_RING) * ilp32::song_event::SIZE as u32;
            let flags = m.soc.read8(e + ilp32::song_event::flags as u32);
            if u32::from(flags) & GT2_EV_ROW != 0 && usize::from(flags >> 5) == QUEUE_VOICE {
                self.rows.push(RowStart {
                    call: u32::from(m.soc.read16(e + ilp32::song_event::frame as u32)),
                    order_pos: m.soc.read8(e + ilp32::song_event::order_pos as u32),
                    row: m.soc.read8(e + ilp32::song_event::row as u32),
                });
            }
            self.tail = self.tail.wrapping_add(1);
        }
    }

    fn run_until(&mut self, m: &mut Machine, fw: &Firmware, done: impl Fn(&[RowStart]) -> bool) {
        for _ in 0..QUEUE_WATCH_MS / 20 {
            self.read(m, fw);
            if done(&self.rows) {
                return;
            }
            m.run_ms(20);
        }
        panic!("the song never got there");
    }
}

struct HostPlay {
    t: sidou_tests::transport::Transport,
    rows: Vec<RowStart>,
    channels: std::collections::BTreeMap<u32, Vec<u8>>,
}

fn host_play(song: &mut Song, pos: u32, calls: u32) -> HostPlay {
    let mut h = HostPlay {
        t: sidou_tests::transport::Transport::new(song),
        rows: Vec::new(),
        channels: std::collections::BTreeMap::new(),
    };
    assert!(h.t.play(0, pos));
    while h.t.calls() < calls {
        h.t.pass();
        let before = h.t.calls();
        h.t.block_silent();
        if h.t.calls() != before {
            let raw = &h.t.sc.player.chn as *const _ as *const u8;
            h.channels.insert(
                before,
                unsafe { std::slice::from_raw_parts(raw, QUEUE_CHANNEL_BYTES) }.to_vec(),
            );
        }
        for e in h.t.events() {
            if u32::from(e.flags) & GT2_EV_ROW != 0 && usize::from(e.flags >> 5) == QUEUE_VOICE {
                h.rows.push(RowStart {
                    call: u32::from(e.frame),
                    order_pos: e.order_pos,
                    row: e.row,
                });
            }
        }
    }
    h
}

fn device_channels_at(m: &mut Machine, fw: &Firmware, call: u32) -> Vec<u8> {
    let at = transport(fw) + (ilp32::song_ctl::player + ilp32::gt2_player::chn) as u32;
    let calls = transport(fw) + ilp32::song_ctl::calls as u32;
    while m.soc.read32(calls) <= call {
        m.run_cycles(2_000);
    }
    assert_eq!(m.soc.read32(calls), call + 1, "read right after the call");
    (0..QUEUE_CHANNEL_BYTES as u32)
        .map(|i| m.soc.read8(at + i))
        .collect()
}

#[test]
fn play_on_order_queues_an_entry_that_starts_on_the_exact_call_of_the_bar_end() {
    let Some((_, fw)) = build_and_firmware("the ORDER queue test") else {
        return;
    };
    let mut m = Machine::boot(&fw.image);
    run_past_boot(&mut m, &fw);
    open_song_pages(&mut m, ORDER_PAGES, UI_WAIT_MS / 4);
    assert_eq!(top_view(&mut m, &fw), fw.symbol("song_pages_order_view"));
    let mut song = song_in_device(&mut m, &fw);
    let entries = unsafe { gt2_order_entries(song.ptr(), 0, QUEUE_VOICE as u32) };
    assert!(
        entries >= 2,
        "the first song's voice 1 has {entries} entries"
    );
    let mut ev = EventTail::new(&mut m, &fw);
    press_up_at_once(&mut m, PLAY);
    ev.run_until(&mut m, &fw, |r| {
        r.last()
            .is_some_and(|s| s.row % QUEUE_BAR_ROWS == QUEUE_PRESS_ROW)
    });
    let playing = ev.rows.last().unwrap().order_pos;
    let queued = (u32::from(playing) + 1) % entries;
    m.turn(SELECT, queued as i32 - i32::from(playing));
    m.run_ms(DURING_STEP_MS);
    press_up_at_once(&mut m, PLAY);
    m.run_ms(DURING_STEP_MS);
    let pressed = field32(&mut m, &fw, ilp32::song_ctl::calls);
    assert_eq!(
        m.soc
            .read8(transport(&fw) + ilp32::song_ctl::queue_pos as u32),
        queued as u8,
        "PLAY on another entry queues it"
    );
    ev.run_until(&mut m, &fw, |r| {
        r.iter()
            .any(|s| s.call > pressed && u32::from(s.order_pos) == queued && s.row == 0)
    });
    let landed = *ev
        .rows
        .iter()
        .find(|s| s.call > pressed && u32::from(s.order_pos) == queued && s.row == 0)
        .unwrap();
    let plain = host_play(&mut song, 0, landed.call + QUEUE_COMPARED_CALLS);
    let bar_end = *plain
        .rows
        .iter()
        .find(|s| s.call > pressed && s.row % QUEUE_BAR_ROWS == 0)
        .expect("the plain song reaches the bar's end");
    assert_eq!(
        landed.call, bar_end.call,
        "entry {queued:02X}'s row 0 starts on the call the bar would have ended on"
    );
    let before: Vec<RowStart> = ev
        .rows
        .iter()
        .copied()
        .filter(|s| s.call < landed.call)
        .collect();
    let plain_before: Vec<RowStart> = plain
        .rows
        .iter()
        .copied()
        .filter(|s| s.call < landed.call && s.call >= before[0].call)
        .collect();
    assert_eq!(
        before, plain_before,
        "the song plays as ever until the bar's end"
    );
    let reference = host_play(&mut song, queued, 2 * QUEUE_COMPARED_CALLS);
    let first = reference.rows[0];
    assert_eq!((first.order_pos, first.row), (queued as u8, 0));
    let later = field32(&mut m, &fw, ilp32::song_ctl::calls) + 2;
    for call in later..later + 3 {
        assert_eq!(
            device_channels_at(&mut m, &fw, call),
            reference.channels[&(first.call + call - landed.call)],
            "call {call}: every voice plays entry {queued:02X} as PLAY from it would"
        );
    }
    assert!(later - landed.call < QUEUE_COMPARED_CALLS);
    assert_eq!(
        m.soc
            .read8(transport(&fw) + ilp32::song_ctl::queue_pos as u32),
        SONG_QUEUE_NONE as u8,
        "the queue is spent"
    );
    press_up_at_once(&mut m, PLAY);
    m.run_ms(100);
    assert_eq!(
        m.soc
            .read8(transport(&fw) + ilp32::song_ctl::isr_playing as u32),
        0,
        "PLAY on the playing entry stops"
    );
}
