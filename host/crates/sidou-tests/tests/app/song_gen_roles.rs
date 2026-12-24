// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use sidou_sys::*;
use sidou_tests::song::{kit_instr, tag, SngSpec, Song as Model, REST as R};

use crate::song_gen::{
    roll_with_seed_at_a_fixed_time, DENSITY_BUSY, DENSITY_FULL, RANGE_BASS, RANGE_ONE_OCTAVE,
    SCALE_MAJOR, SCALE_MINOR_PENTATONIC,
};
use crate::song_view::{open_tracker, Song};
use crate::step_view::{
    open_step, pattern, popup, reference_calls, set_dice_all, settle, sidou_calls, snapshot, C3,
    SCALES,
};

const LEAD: u8 = 1;
const KICK: u8 = 3;
const SNARE: u8 = 4;
const DRUMS: usize = GT2_KIT_DRUMS as usize;
const LEAD_ROWS: [(u8, u8); 2] = [(0x41, 0x00), (0xff, 0x00)];

pub(crate) fn song(kit: bool, used: usize) -> Model {
    let mut s = SngSpec::new();
    let (wave, pulse) = unsafe {
        (
            (&raw const gt2_kit_wave).read(),
            (&raw const gt2_kit_pulse).read(),
        )
    };
    let mut w: Vec<(u8, u8)> = Vec::new();
    if kit {
        w.extend(wave[0].iter().copied().zip(wave[1].iter().copied()));
    }
    w.extend(std::iter::repeat_n((0x41, 0x0c), used));
    let lead = w.len() as u8 + 1;
    w.extend(LEAD_ROWS);
    let p: Vec<(u8, u8)> = pulse[0]
        .iter()
        .copied()
        .zip(pulse[1].iter().copied())
        .collect();
    let mut ins = [[0u8; 25]; 2];
    ins[0][..9].copy_from_slice(&[0x19, 0xa8, lead, 1, 0, 0, 0, 2, 0x41]);
    ins[1][..9].copy_from_slice(&[0x12, 0x98, lead, 1, 0, 0, 0, 2, 0x41]);
    s.instr = ins.to_vec();
    if kit {
        s.instr.extend((0..DRUMS).map(kit_instr));
    }
    s.tables = vec![w, p, vec![], vec![]];
    s.patterns = (0..3).map(|_| (vec![R; 16], [0xff, 0, 0, 0])).collect();
    let mut m = Model::host();
    m.read(&s.encode(), 0).unwrap();
    m
}

fn set_role(s: &mut Song, lane: usize, role: u32) {
    let mut scene = song_scene {
        count: 3,
        ..Default::default()
    };
    scene.role[lane] = role as u8;
    assert_eq!(
        unsafe { song_ext_set_scene(s.ui.v.song.song.cast_mut(), &scene) },
        0
    );
}

fn stepping(m: Model) -> Song {
    let mut s = Song::playing(Some(m));
    open_step(&mut s);
    s
}

fn wave_rows_in_use(s: &Song) -> Vec<(u8, u8)> {
    let song = unsafe { &*s.ui.v.song.song };
    let t = GT2_WTBL as usize;
    let mut n = GT2_TABLE_ROWS as usize;
    while n > 0 && song.ltable[t][n - 1] | song.rtable[t][n - 1] == 0 {
        n -= 1;
    }
    (0..n)
        .map(|r| (song.ltable[t][r], song.rtable[t][r]))
        .collect()
}

fn chord_rows(c: u32, first: u32) -> Vec<(u8, u8)> {
    let (mut l, mut r) = ([0u8; 5], [0u8; 5]);
    let n = unsafe { song_gen_chord_rows(c, first, l.as_mut_ptr(), r.as_mut_ptr()) } as usize;
    (0..n).map(|i| (l[i], r[i])).collect()
}

const CHORD_TONES: [&[u8]; 4] = [&[0, 4, 7], &[0, 3, 7], &[0, 5, 7], &[0, 4, 7, 10]];

#[test]
fn the_chord_programs_are_plain_wavetable_rows_that_keep_the_waveform() {
    assert_eq!(
        chord_rows(SONG_GEN_MAJ, 5),
        [(0, 0), (0, 4), (0, 7), (0xff, 5)]
    );
    assert_eq!(
        chord_rows(SONG_GEN_MIN, 9),
        [(0, 0), (0, 3), (0, 7), (0xff, 9)]
    );
    assert_eq!(
        chord_rows(SONG_GEN_SUS4, 1),
        [(0, 0), (0, 5), (0, 7), (0xff, 1)]
    );
    assert_eq!(
        chord_rows(SONG_GEN_7, 200),
        [(0, 0), (0, 4), (0, 7), (0, 10), (0xff, 200)]
    );
    let names: Vec<String> = (0..SONG_GEN_CHORDS)
        .map(|c| {
            unsafe { std::ffi::CStr::from_ptr(song_gen_chord_name(c)) }
                .to_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(names, ["MAJ", "MIN", "SUS4", "7"]);
}

#[test]
fn dice_on_an_arp_lane_writes_chords_in_the_scale_and_the_programs_once() {
    let mut s = stepping(song(false, 0));
    set_role(&mut s, 0, SONG_ROLE_ARP);
    set_dice_all(
        &mut s,
        DENSITY_BUSY,
        SCALE_MAJOR,
        0,
        SONG_DICE_RANGE_DEFAULT,
    );
    assert_eq!(
        roll_with_seed_at_a_fixed_time(&mut s, 7).as_deref(),
        Some("NEW CHORDS")
    );
    assert_eq!(s.ui.v.song.gen_.run, 0, "the run is over");
    let mut want = LEAD_ROWS.to_vec();
    for (c, at) in [
        (SONG_GEN_MAJ, 3),
        (SONG_GEN_MIN, 7),
        (SONG_GEN_SUS4, 11),
        (SONG_GEN_7, 15),
    ] {
        want.extend(chord_rows(c, at));
    }
    assert_eq!(
        wave_rows_in_use(&s),
        want,
        "the programs after the lead's rows"
    );
    let starts = [3u8, 7, 11, 15];
    let p = pattern(&s, 0);
    let mut kinds = std::collections::BTreeSet::new();
    for (r, c) in p.iter().enumerate() {
        if c[0] >= GT2_FIRSTNOTE as u8 && c[0] <= GT2_LASTNOTE as u8 {
            assert_eq!(
                (c[1], c[2]),
                (LEAD, 8),
                "row {r}: the lane's instrument and 8XX"
            );
            let k = starts
                .iter()
                .position(|&x| x == c[3])
                .expect("a chord's first row");
            kinds.insert(k);
            for t in CHORD_TONES[k] {
                let d = (c[0] + t - C3) % 12;
                assert!(
                    SCALES[3].contains(&d),
                    "row {r}: {k} on {} leaves the scale",
                    c[0]
                );
            }
        } else {
            assert_eq!(c[2], 0, "row {r}: a rest has no chord");
        }
    }
    assert!(kinds.len() >= 2, "more than one chord: {kinds:?}");
    assert_eq!(
        p,
        [
            [0x89, 1, 8, 3],
            [0xbe, 0, 0, 0],
            [0x97, 1, 8, 3],
            [0xbe, 0, 0, 0],
            [0x8d, 1, 8, 7],
            [0x86, 1, 8, 11],
            [0x86, 1, 8, 11],
            [0xbe, 0, 0, 0],
            [0xbd, 0, 0, 0],
            [0xbd, 0, 0, 0],
            [0x92, 1, 8, 11],
            [0xbe, 0, 0, 0],
            [0x84, 1, 8, 11],
            [0xbe, 0, 0, 0],
            [0x90, 1, 8, 11],
            [0x89, 1, 8, 3],
        ],
        "seed 7's cells"
    );
    let before = wave_rows_in_use(&s);
    assert_eq!(
        roll_with_seed_at_a_fixed_time(&mut s, 99).as_deref(),
        Some("NEW CHORDS")
    );
    assert_eq!(wave_rows_in_use(&s), before);
    assert!(pattern(&s, 0).iter().any(|c| c[2] == 8));
}

#[test]
fn an_arp_roll_with_no_room_for_the_programs_says_table_full_and_writes_nothing() {
    let mut s = stepping(song(false, 250));
    set_role(&mut s, 0, SONG_ROLE_ARP);
    let (rows, cells) = (wave_rows_in_use(&s), pattern(&s, 0));
    assert_eq!(
        roll_with_seed_at_a_fixed_time(&mut s, 7).as_deref(),
        Some("TABLE FULL")
    );
    assert_eq!(s.ui.v.song.gen_.run, 0);
    assert_eq!(wave_rows_in_use(&s), rows);
    assert_eq!(pattern(&s, 0), cells);
}

#[test]
fn goattrackers_player_plays_a_chord_lane_as_sidous_does() {
    let mut s = stepping(song(false, 0));
    set_role(&mut s, 0, SONG_ROLE_ARP);
    set_dice_all(&mut s, DENSITY_FULL, SCALE_MAJOR, 0, RANGE_ONE_OCTAVE);
    roll_with_seed_at_a_fixed_time(&mut s, 7);
    let m = snapshot(&s);
    let sng = m.write(false);
    let (ours, theirs) = (sidou_calls(&m, 300), reference_calls(&sng, 300));
    assert_eq!(ours, theirs);
    let mut freq = std::collections::BTreeSet::new();
    let (mut lo, mut hi) = (0u8, 0u8);
    for c in &theirs[..60] {
        for &(reg, v) in c {
            match reg {
                0 => lo = v,
                1 => hi = v,
                _ => {}
            }
        }
        freq.insert(u16::from(hi) << 8 | u16::from(lo));
    }
    assert!(freq.len() >= 4, "the chords' tones: {freq:?}");
}

#[test]
fn tracker_names_the_chord_a_row_points_at() {
    let mut s = Song::playing(Some(song(false, 0)));
    open_tracker(&mut s.ui);
    set_role(&mut s, 0, SONG_ROLE_ARP);
    set_dice_all(
        &mut s,
        DENSITY_BUSY,
        SCALE_MAJOR,
        0,
        SONG_DICE_RANGE_DEFAULT,
    );
    assert_eq!(
        roll_with_seed_at_a_fixed_time(&mut s, 7).as_deref(),
        Some("NEW CHORDS")
    );
    s.ui.turn(PANEL_ENC_SELECT, 4);
    settle(&mut s.ui);
    assert_eq!(pattern(&s, 0)[4], [0x8d, 1, 8, 7]);
    let say = s.ui.small(TRACKER_VIEW_SAY_ROW as usize, 0, 20);
    assert_eq!(say, "V1 8 07 CHORD A MIN ");
}

#[test]
fn dice_on_a_bass_and_drums_lane_puts_the_kit_on_the_strong_beats_and_the_bass_between() {
    let rhythms: [(u32, &[usize], &[usize]); 5] = [
        (0, &[0, 8], &[4, 12]),
        (1, &[0, 8], &[4, 12]),
        (2, &[0, 3, 8, 11], &[6, 14]),
        (3, &[0, 4, 8, 12], &[]),
        (4, &[0, 7, 10], &[4, 12]),
    ];
    for (rhythm, kicks, snares) in rhythms {
        let mut s = stepping(song(true, 0));
        set_role(&mut s, 0, SONG_ROLE_BASS_DRUMS);
        set_dice_all(
            &mut s,
            DENSITY_BUSY,
            SCALE_MINOR_PENTATONIC,
            rhythm,
            RANGE_BASS,
        );
        assert_eq!(
            roll_with_seed_at_a_fixed_time(&mut s, 7).as_deref(),
            Some("NEW PATTERN")
        );
        let p = pattern(&s, 0);
        let mut bass = 0;
        for (r, c) in p.iter().enumerate() {
            let note = c[0] >= GT2_FIRSTNOTE as u8 && c[0] <= GT2_LASTNOTE as u8;
            if kicks.contains(&r) {
                assert_eq!(
                    *c,
                    [C3, KICK_OVER_LEAD, 0, 0],
                    "rhythm {rhythm}: row {r} the kick, then the root"
                );
            } else if snares.contains(&r) {
                assert_eq!(c[1], SNARE_OVER_LEAD, "rhythm {rhythm}: row {r} the snare");
                assert!(
                    note && SCALES[0].contains(&((c[0] + 24 - C3) % 12)),
                    "rhythm {rhythm}: row {r} the snare, then a note of the scale"
                );
            } else if note {
                assert_eq!(c[1], LEAD, "rhythm {rhythm}: row {r} the lane's instrument");
                let d = (c[0] + 24 - C3) % 12;
                assert!(
                    SCALES[0].contains(&d),
                    "rhythm {rhythm}: row {r} in the scale"
                );
                assert!(c[0] < C3 + 12, "rhythm {rhythm}: row {r} BASS's octaves");
                bass += 1;
            } else {
                assert_eq!(c[1], 0, "rhythm {rhythm}: row {r} no instrument");
            }
        }
        assert!(bass > 0, "rhythm {rhythm}: a bass between");
        let m = snapshot(&s);
        let sng = m.write(false);
        assert_eq!(
            sidou_calls(&m, 200),
            reference_calls(&sng, 200),
            "rhythm {rhythm}"
        );
    }
}

pub(crate) const KICK_OVER_LEAD: u8 = 11;
pub(crate) const SNARE_OVER_LEAD: u8 = 12;
const VOICE1_FREQ_LO: u8 = 0;
const VOICE1_CONTROL: u8 = 4;

fn bass_and_drums(kit: bool, used: usize) -> Song {
    let mut s = stepping(song(kit, used));
    set_role(&mut s, 0, SONG_ROLE_BASS_DRUMS);
    set_dice_all(&mut s, DENSITY_BUSY, SCALE_MINOR_PENTATONIC, 0, RANGE_BASS);
    s
}

pub(crate) fn diced_bass_and_drums() -> Model {
    let mut s = bass_and_drums(true, 0);
    roll_with_seed_at_a_fixed_time(&mut s, 7);
    snapshot(&s)
}

fn put_cell(m: &mut Model, row: u32, cell: [u8; 4]) {
    let mut e = gt2_edit::default();
    unsafe {
        assert_eq!(gt2_set_row(m.ptr_mut(), 0, row, cell.as_ptr(), &mut e), 0);
        gt2_edit_apply(m.ptr_mut(), &e);
        gt2_edit_commit(m.ptr_mut(), &e);
    }
}

fn voice1_after_each_call(calls: &[Vec<(u8, u8)>]) -> Vec<(u8, u16)> {
    let mut regs = [0u8; 25];
    calls
        .iter()
        .map(|writes| {
            for &(reg, v) in writes {
                regs[usize::from(reg)] = v;
            }
            let lo = usize::from(VOICE1_FREQ_LO);
            (
                regs[usize::from(VOICE1_CONTROL)],
                u16::from_le_bytes([regs[lo], regs[lo + 1]]),
            )
        })
        .collect()
}

#[test]
fn a_drum_over_the_bass_opens_as_the_drum_and_goes_on_as_the_bass_on_its_note() {
    let mut s = bass_and_drums(true, 0);
    roll_with_seed_at_a_fixed_time(&mut s, 7);
    let play = |instr: u8| {
        let mut m = snapshot(&s);
        for r in 0..16 {
            put_cell(&mut m, r, if r == 0 { [C3, instr, 0, 0] } else { R });
        }
        voice1_after_each_call(&sidou_calls(&m, 12))
    };
    let bass = play(LEAD).last().copied().unwrap();
    assert_eq!(bass.0, 0x41);
    for (instr, drum, noisy) in [
        (KICK_OVER_LEAD, KICK, false),
        (SNARE_OVER_LEAD, SNARE, true),
    ] {
        let heard = play(instr);
        let on = heard.iter().position(|v| v.0 & 1 == 1).unwrap();
        assert_eq!(
            heard[on..on + 3].iter().any(|v| v.0 == 0x81),
            noisy,
            "instrument {instr}: {heard:02x?}"
        );
        assert!(
            heard[on..on + 3].iter().all(|v| v.1 != bass.1),
            "instrument {instr} opens on the drum's own pitches: {heard:02x?}"
        );
        assert!(
            heard[on + 3..].iter().all(|v| *v == bass),
            "instrument {instr} goes on as the bass: {heard:02x?}"
        );
        let alone = play(drum);
        assert_eq!(
            alone.iter().position(|v| v.0 & 1 == 1),
            Some(on),
            "it strikes when the kit's own drum does"
        );
    }
}

#[test]
fn rolling_again_writes_no_second_pair_and_another_bass_gets_its_own() {
    let mut s = bass_and_drums(true, 0);
    let before = wave_rows_in_use(&s).len();
    roll_with_seed_at_a_fixed_time(&mut s, 7);
    let rows = wave_rows_in_use(&s);
    assert_eq!(rows.len(), before + 8, "four rows a drum");
    for seed in 8..11 {
        roll_with_seed_at_a_fixed_time(&mut s, seed);
    }
    assert_eq!(wave_rows_in_use(&s), rows);
    s.ui.v.step.instr[0] = KICK_OVER_LEAD;
    roll_with_seed_at_a_fixed_time(&mut s, 7);
    assert_eq!(wave_rows_in_use(&s), rows, "a pair's bass is the lane's");
    assert_eq!(pattern(&s, 0)[0][1], KICK_OVER_LEAD);
    s.ui.v.step.instr[0] = 2;
    roll_with_seed_at_a_fixed_time(&mut s, 7);
    assert_eq!(pattern(&s, 0)[0][1], SNARE_OVER_LEAD + 1);
    assert_eq!(pattern(&s, 0)[4][1], SNARE_OVER_LEAD + 2);
}

#[test]
fn a_bass_and_drums_roll_without_room_for_the_pair_uses_the_plain_kit() {
    let mut full = song(true, 0);
    for i in unsafe { &mut *full.ptr_mut() }.instr.iter_mut().skip(10) {
        i[0] = 1;
    }
    let crowded = {
        let mut s = stepping(full);
        set_role(&mut s, 0, SONG_ROLE_BASS_DRUMS);
        s
    };
    for (what, mut s) in [
        ("the wavetable", bass_and_drums(true, 201)),
        ("the instruments", crowded),
    ] {
        let rows = wave_rows_in_use(&s);
        assert_eq!(
            roll_with_seed_at_a_fixed_time(&mut s, 7).as_deref(),
            Some("PLAIN KIT"),
            "{what}"
        );
        assert_eq!(wave_rows_in_use(&s), rows, "{what}: nothing written");
        let p = pattern(&s, 0);
        assert_eq!(p[0], [C3, KICK, 0, 0], "{what}");
        assert_eq!(p[4], [C3, SNARE, 0, 0], "{what}");
    }
}

#[test]
fn a_staccato_drum_over_the_bass_holds_a_second_row_for_the_bass() {
    let mut s = bass_and_drums(true, 0);
    set_dice_all(&mut s, 0, SCALE_MINOR_PENTATONIC, 0, RANGE_BASS);
    let (mut held, mut cut) = (0, 0);
    for seed in 1..=8 {
        roll_with_seed_at_a_fixed_time(&mut s, seed);
        let p = pattern(&s, 0);
        for r in (0..16).step_by(4) {
            if is_note(p[r + 1][0]) {
                continue;
            }
            assert_eq!(p[r + 1][0], GT2_REST as u8, "seed {seed}: row {r} rings on");
            held += 1;
            if !is_note(p[r + 2][0]) {
                assert_eq!(p[r + 2][0], GT2_KEYOFF as u8, "seed {seed}: row {r} ends");
                cut += 1;
            }
        }
    }
    assert!(held > 0 && cut > 0, "{held} held, {cut} cut");
}

fn is_note(n: u8) -> bool {
    (GT2_FIRSTNOTE as u8..=GT2_LASTNOTE as u8).contains(&n)
}

fn locked(s: &Song, row: usize, param: u32) -> bool {
    crate::step_view::locks(s)
        .iter()
        .any(|&(p, r, q, _)| p == 0 && usize::from(r) == row && u32::from(q) == param)
}

#[test]
fn dice_on_an_acid_lane_slides_only_into_a_next_note_and_accents_only_notes() {
    let mut s = stepping(song(false, 0));
    set_role(&mut s, 0, SONG_ROLE_ACID);
    set_dice_all(&mut s, DENSITY_BUSY, SCALE_MINOR_PENTATONIC, 0, RANGE_BASS);
    let (mut notes, mut slides, mut accents) = (0, 0, 0);
    for seed in 1..=12 {
        assert_eq!(
            roll_with_seed_at_a_fixed_time(&mut s, seed).as_deref(),
            Some("NEW PATTERN")
        );
        let p = pattern(&s, 0);
        for (r, c) in p.iter().enumerate() {
            let note = is_note(c[0]);
            let next = p.get(r + 1).is_some_and(|n| is_note(n[0]));
            let (slide, accent) = (
                locked(&s, r, SONG_LOCK_SLIDE),
                locked(&s, r, SONG_LOCK_ACCENT),
            );
            assert!(
                !slide || (note && next),
                "seed {seed}: row {r} slides into no note"
            );
            assert!(!accent || note, "seed {seed}: row {r} accents a rest");
            if note {
                assert!(c[0] < C3 + 12, "seed {seed}: row {r} BASS's octaves");
            }
            notes += usize::from(note);
            slides += usize::from(slide);
            accents += usize::from(accent);
        }
    }
    println!("{notes} notes, {slides} slides, {accents} accents over 12 rolls");
    assert!(
        slides > 0 && slides < notes / 2,
        "some notes slide, not most"
    );
    assert!(
        accents > 0 && accents < notes / 2,
        "some notes are accented, not most"
    );
}

#[test]
fn a_bass_and_drums_roll_without_the_kit_says_no_drum_kit() {
    let mut s = stepping(song(false, 0));
    set_role(&mut s, 0, SONG_ROLE_BASS_DRUMS);
    let cells = pattern(&s, 0);
    assert_eq!(
        roll_with_seed_at_a_fixed_time(&mut s, 7).as_deref(),
        Some("NO DRUM KIT")
    );
    assert_eq!(s.ui.v.song.gen_.run, 0);
    assert_eq!(pattern(&s, 0), cells);
    let k = song(true, 0);
    assert_eq!(unsafe { gt2_kit_find(k.ptr(), GT2_KIT_KICK) }, 3);
    assert_eq!(unsafe { gt2_kit_find(k.ptr(), GT2_KIT_SNARE) }, 4);
    assert_eq!(
        unsafe { gt2_kit_find(song(false, 0).ptr(), GT2_KIT_KICK) },
        0
    );
}

#[test]
fn presets_with_edit_and_scl_held_sets_the_lanes_role_into_the_scene_chunk() {
    let mut s = stepping(song(true, 0));
    s.ui.turn(PANEL_ENC_SELECT, 1);
    let before = pattern(&s, 1);
    s.ui.hold(PANEL_BTN_EDIT, true);
    s.ui.down(PANEL_BTN_SCL);
    settle(&mut s.ui);
    let top = STEP_VIEW_HELD_ROW as usize;
    assert_eq!(s.ui.small(top + 9, 19, 8), "PRE ROLE");
    assert_eq!(s.ui.small(top + 10, 19, 10), "AUTO      ");
    s.ui.turn(PANEL_ENC_PRESETS, 3);
    settle(&mut s.ui);
    assert_eq!(s.ui.small(top + 10, 19, 10), "BASS+DRUMS");
    assert_eq!(
        popup(&s, PANEL_ENC_PRESETS, true),
        Some(("ROLE".into(), "BASS+DRUMS".into(), 3, 7))
    );
    s.ui.turn(PANEL_ENC_PRESETS, 1);
    settle(&mut s.ui);
    assert_eq!(s.ui.small(top + 10, 19, 10), "ACID      ");
    s.ui.turn(PANEL_ENC_PRESETS, 1);
    settle(&mut s.ui);
    assert_eq!(s.ui.small(top + 10, 19, 10), "ARP       ");
    s.ui.turn(PANEL_ENC_PRESETS, 9);
    settle(&mut s.ui);
    assert_eq!(
        s.ui.small(top + 10, 19, 10),
        "NONE      ",
        "it stops at the end"
    );
    s.ui.turn(PANEL_ENC_PRESETS, -4);
    let song = s.ui.v.song.song.cast_mut();
    unsafe { (*song).pending = 1 };
    s.ui.turn(PANEL_ENC_PRESETS, 1);
    assert_eq!(s.ui.toast().as_deref(), Some("WAITING"));
    s.ui.turn(PANEL_ENC_K1, 1);
    assert_eq!(
        s.ui.toast().as_deref(),
        Some("WAITING"),
        "DICE's settings too"
    );
    unsafe { (*song).pending = 0 };
    s.ui.turn(PANEL_ENC_K1, -1);
    s.ui.up(PANEL_BTN_SCL);
    s.ui.hold(PANEL_BTN_EDIT, false);
    settle(&mut s.ui);
    assert_eq!(pattern(&s, 1), before, "a turn: no roll");
    assert_eq!(
        s.ui.v.step.instr[1], 1,
        "PRESETS left the lane's instrument"
    );
    let chunk = snapshot(&s).ext_find(tag(b"SCNE")).unwrap();
    assert_eq!(chunk, [1, 0, 3, 0, SONG_ROLE_BASS_DRUMS as u8, 0]);
    assert_eq!(
        roll_with_seed_at_a_fixed_time(&mut s, 7).as_deref(),
        Some("NEW PATTERN")
    );
    assert_eq!(pattern(&s, 1)[0][1], KICK_OVER_LEAD);
}

#[test]
fn the_scene_chunk_keeps_bass_and_drums_through_a_save_and_an_older_reader() {
    let mut m = song(true, 0);
    let mut v = song_scene {
        count: 3,
        drums: 1,
        ..Default::default()
    };
    v.role[..3].copy_from_slice(&[SONG_ROLE_BASS_DRUMS as u8, SONG_ROLE_ARP as u8, 0]);
    v.drum[0] = [5, SONG_DRUM_HAT as u8];
    assert_eq!(unsafe { song_ext_set_scene(m.ptr_mut(), &v) }, 0);
    let file = m.write(true);
    let mut back = Model::host();
    back.read(&file, 0).unwrap();
    assert_eq!(
        back.ext_find(tag(b"SCNE")).unwrap(),
        [
            1,
            0,
            3,
            SONG_ROLE_BASS_DRUMS as u8,
            SONG_ROLE_ARP as u8,
            0,
            1,
            5,
            3
        ]
    );
    let mut got = song_scene::default();
    assert_eq!(unsafe { song_ext_get_scene(back.ptr(), &mut got) }, 1);
    assert_eq!(
        (got.count, got.role[0], got.drums, got.drum[0]),
        (3, 6, 1, [5, 3])
    );
}
