// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::ffi::c_void;

use sidou_sys::*;
use sidou_tests::song::*;
use sidou_tests::transport::*;

const SONG_NAME_BYTE: usize = 4;

fn three_channels_of_8_row_patterns() -> Vec<u8> {
    let p0 = vec![
        row(0x60 + 36, 1),
        REST,
        REST,
        REST,
        row(0x60 + 40, 0),
        REST,
        REST,
        REST,
    ];
    let p1 = vec![row(0x60 + 24, 1), REST, REST, REST, REST, REST, REST, REST];
    let p2 = vec![row(0x60 + 19, 1), REST, REST, REST, REST, REST, REST, REST];
    let mut s = SngSpec::new();
    s.orders = vec![vec![(vec![0], 0), (vec![1], 0), (vec![2], 0)]];
    let mut ins = [0u8; 25];
    ins[..9].copy_from_slice(&[0x09, 0xa0, 1, 1, 0, 0, 0, 2, 0x09]);
    s.instr = vec![ins];
    s.tables = vec![
        vec![(0x41, 0x00), (0xff, 0x00)],
        vec![(0x88, 0x00), (0xff, 0x00)],
        vec![],
        vec![],
    ];
    s.patterns = vec![p0, p1, p2]
        .into_iter()
        .map(|p| (p, [0xff, 0, 0, 0]))
        .collect();
    s.encode()
}

fn song() -> Song {
    Song::host_from(&three_channels_of_8_row_patterns())
}

fn locks(s: &Song) -> Vec<(u8, u8, u8, u16)> {
    let mut v = vec![song_lock::default(); SONG_LOCKS_MAX as usize];
    let n = unsafe { song_ext_get_locks(s.ptr(), v.as_mut_ptr(), v.len() as u32) } as usize;
    v[..n]
        .iter()
        .map(|l| (l.pattern, l.row, l.param, l.value))
        .collect()
}

fn put(s: &mut Song, p: u32, r: u32, param: u32, v: u32) {
    assert_eq!(unsafe { song_lock_put(s.ptr_mut(), p, r, param, v) }, 0);
}

#[test]
fn locks_stay_sorted_and_round_trip_through_the_trailer() {
    let mut s = song();
    put(&mut s, 2, 5, SONG_LOCK_PULSE, 3000);
    put(&mut s, 0, 3, SONG_LOCK_CUTOFF, 900);
    put(&mut s, 0, 3, SONG_LOCK_RESONANCE, 12);
    put(&mut s, 0, 1, SONG_LOCK_AGE, 100);
    put(&mut s, 0, 3, SONG_LOCK_CUTOFF, 1000);
    let want = vec![
        (0, 1, SONG_LOCK_AGE as u8, 100),
        (0, 3, SONG_LOCK_CUTOFF as u8, 1000),
        (0, 3, SONG_LOCK_RESONANCE as u8, 12),
        (2, 5, SONG_LOCK_PULSE as u8, 3000),
    ];
    assert_eq!(locks(&s), want);
    assert_eq!(
        unsafe { song_lock_put(s.ptr_mut(), 0, 0, SONG_LOCK_CUTOFF, 2048) },
        -1
    );
    assert_eq!(
        unsafe { song_lock_put(s.ptr_mut(), 0, 0, SONG_LOCK_PARAMS, 0) },
        -1
    );
    let mut n = 0u32;
    let rec = unsafe { song_locks_row(s.ptr(), 0, 3, &mut n) };
    assert_eq!(n, 2);
    assert!(!rec.is_null());
    let file = s.write(true);
    let back = Song::host_from(&file);
    assert_eq!(locks(&back), want, "through the trailer");
    assert_eq!(
        unsafe { song_lock_remove(s.ptr_mut(), 0, 3, SONG_LOCK_CUTOFF) },
        1
    );
    assert_eq!(
        unsafe { song_lock_remove(s.ptr_mut(), 0, 3, SONG_LOCK_CUTOFF) },
        0
    );
    assert_eq!(locks(&s).len(), 3);
}

#[test]
fn the_gt2_parts_crc_rule_drops_the_locks() {
    let mut s = song();
    put(&mut s, 0, 3, SONG_LOCK_CUTOFF, 900);
    let mut file = s.write(true);
    file[SONG_NAME_BYTE] ^= 0x20;
    let mut back = Song::host();
    let info = back.read(&file, 0).unwrap();
    assert_eq!(info.msg, "SNG: LOCKS DROPPED");
    assert!(locks(&back).is_empty());
}

fn lock_records(s: &mut Song) -> &mut [u8] {
    let mut len = 0u32;
    let d = unsafe { song_ext_find(s.ptr(), u32::from_le_bytes(*b"LOCK"), &mut len) };
    assert!(!d.is_null(), "no LOCK chunk");
    unsafe { std::slice::from_raw_parts_mut(d.cast_mut().add(3), len as usize - 3) }
}

unsafe extern "C" fn read_bytes(ctx: *mut c_void, at: u32, buf: *mut u8, len: u32) -> u32 {
    let bytes = unsafe { &*ctx.cast::<Vec<u8>>() };
    let n = bytes.len().saturating_sub(at as usize).min(len as usize);
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr().add(at as usize), buf, n) };
    n as u32
}

fn stream_load(s: &mut Song, file: &[u8]) -> (i32, String) {
    let mut w = gt2_stream::default();
    let bytes = file.to_vec();
    let caps = gt2_caps { max_multispeed: 0 };
    unsafe {
        gt2_stream_read_begin(
            &mut w,
            s.ptr_mut(),
            Some(read_bytes),
            (&bytes as *const Vec<u8>).cast_mut().cast(),
            &caps,
        )
    };
    for _ in 0..100_000 {
        let status = unsafe { gt2_stream_read_step(&mut w) };
        if status != 0 {
            let msg = w.info.msg.iter().take_while(|&&c| c != 0);
            return (status, msg.map(|&c| c as u8 as char).collect());
        }
    }
    panic!("the reader did not finish")
}

#[test]
fn a_lock_chunk_out_of_range_or_out_of_order_is_dropped_when_read() {
    let base = || {
        let mut s = song();
        put(&mut s, 0, 1, SONG_LOCK_FILTER_MODE, 2);
        put(&mut s, 0, 3, SONG_LOCK_CUTOFF, 900);
        put(&mut s, 1, 2, SONG_LOCK_PULSE, 3000);
        s
    };
    let good = base().write(true);
    let mut back = Song::host();
    assert_eq!(back.read(&good, 0).unwrap().msg, "");
    assert_eq!(locks(&back).len(), 3, "a good chunk stays");
    assert_eq!(stream_load(&mut Song::host(), &good), (1, String::new()));

    type Damage = (&'static str, fn(&mut [u8]));
    let damage: [Damage; 6] = [
        ("a filter mode of 8", |r| r[3] = 8),
        ("a cutoff past 2047", |r| {
            r[5 + 3..5 + 5].copy_from_slice(&2048u16.to_le_bytes())
        }),
        ("a parameter past the last", |r| {
            r[2] = SONG_LOCK_PARAMS as u8
        }),
        ("a row past GT2_MAX_ROWS", |r| r[1] = GT2_MAX_ROWS as u8),
        ("a pattern past GT2_MAX_PATTERNS", |r| {
            r[10] = GT2_MAX_PATTERNS as u8
        }),
        ("two records out of order", |r| {
            let (a, b) = r.split_at_mut(5);
            a.swap_with_slice(&mut b[..5]);
        }),
    ];
    for (what, f) in damage {
        let mut s = base();
        f(lock_records(&mut s));
        let file = s.write(true);
        let mut back = Song::host();
        let info = back.read(&file, 0).unwrap();
        assert_eq!(info.msg, "SNG: LOCKS DROPPED", "{what}");
        assert!(locks(&back).is_empty(), "{what}: the chunk kept");
        let mut streamed = Song::host();
        assert_eq!(
            stream_load(&mut streamed, &file),
            (1, "SNG: LOCKS DROPPED".to_string()),
            "{what}: streamed"
        );
        assert!(locks(&streamed).is_empty(), "{what}: streamed, kept");
        assert_eq!(
            streamed.write(true),
            back.write(true),
            "{what}: both readers alike"
        );
    }
}

#[test]
fn pattern_edits_carry_their_locks() {
    let mut s = song();
    put(&mut s, 0, 2, SONG_LOCK_CUTOFF, 100);
    put(&mut s, 0, 5, SONG_LOCK_CUTOFF, 500);
    put(&mut s, 0, 7, SONG_LOCK_PULSE, 700);
    put(&mut s, 1, 5, SONG_LOCK_CUTOFF, 900);
    let p = s.ptr_mut();
    let edit = |f: &dyn Fn(*mut gt2_song, &mut gt2_edit) -> u32| {
        let mut e = gt2_edit::default();
        assert_eq!(f(p, &mut e), GT2_OK);
        unsafe { gt2_edit_commit(p, &e) };
    };
    edit(&|s, e| unsafe { gt2_pattern_insert_row(s, 0, 3, e) });
    assert_eq!(
        locks(&s),
        vec![
            (0, 2, 0, 100),
            (0, 6, 0, 500),
            (0, 8, 4, 700),
            (1, 5, 0, 900)
        ],
        "a row inserted at 3: the locks after it move down"
    );
    edit(&|s, e| unsafe { gt2_pattern_delete_row(s, 0, 2, e) });
    assert_eq!(
        locks(&s),
        vec![(0, 5, 0, 500), (0, 7, 4, 700), (1, 5, 0, 900)],
        "row 2 deleted: its lock goes, the others move up"
    );
    edit(&|s, e| unsafe { gt2_pattern_resize(s, 0, 6, e) });
    assert_eq!(
        locks(&s),
        vec![(0, 5, 0, 500), (1, 5, 0, 900)],
        "cut to 6 rows"
    );
    let mut e = gt2_edit::default();
    assert_eq!(unsafe { gt2_pattern_insert_row(p, 0, 0, &mut e) }, GT2_OK);
    unsafe { gt2_edit_cancel(p, &e) };
    assert_eq!(locks(&s), vec![(0, 5, 0, 500), (1, 5, 0, 900)], "a cancel");
}

fn cutoff_pulse_and_row_per_call(s: &mut Song, calls: u32) -> (Transport, Vec<(u32, u32, u8, u8)>) {
    let mut t = Transport::new(s);
    assert!(t.play(0, 0));
    let mut out = Vec::new();
    while t.calls() < calls {
        t.pass();
        let c = t.calls();
        t.block_silent();
        if t.calls() != c {
            out.push((
                t.chip.fc,
                t.chip.osc[0].pw,
                t.sc.row_pat[0],
                t.sc.row_row[0],
            ));
        }
    }
    (t, out)
}

#[test]
fn a_locked_row_holds_its_values_and_the_song_returns_after() {
    let mut plain = song();
    let (t0, base) = cutoff_pulse_and_row_per_call(&mut plain, 300);
    let mut s = song();
    put(&mut s, 0, 3, SONG_LOCK_CUTOFF, 1234);
    put(&mut s, 0, 3, SONG_LOCK_PULSE, 0x321);
    put(&mut s, 0, 6, SONG_LOCK_PULSE, 0x777);
    let (t, got) = cutoff_pulse_and_row_per_call(&mut s, 300);
    let mut locked = 0;
    for (k, (&(fc, pw, pat, r), &(fc0, pw0, _, _))) in got.iter().zip(&base).enumerate() {
        match (pat, r) {
            (0, 3) => {
                assert_eq!((fc, pw), (1234, 0x321), "call {k}: row 3 locked");
                locked += 1;
            }
            (0, 6) => {
                assert_eq!((fc, pw), (fc0, 0x777), "call {k}: row 6's pulse");
                locked += 1;
            }
            _ => assert_eq!((fc, pw), (fc0, pw0), "call {k}: row {r}, the song's own"),
        }
    }
    assert!(locked > 20, "{locked} locked calls");
    assert!(player_state(&t.sc.player) == player_state(&t0.sc.player));
}

static mut TOLD: Vec<(u32, i32)> = Vec::new();

unsafe extern "C" fn told(_ctx: *mut c_void, field: u32, value: i32) {
    unsafe { (*std::ptr::addr_of_mut!(TOLD)).push((field, value)) };
}

#[test]
fn a_character_lock_reaches_the_hook_and_goes_after_its_row() {
    let mut s = song();
    put(&mut s, 0, 2, SONG_LOCK_THUMP, 90);
    let mut t = Transport::new(&mut s);
    let hooks = song_chip_hooks {
        chip_a_song: None,
        chip_a_keys: None,
        chip_a_character: Some(told),
        ctx: std::ptr::null_mut(),
    };
    unsafe { song_ctl_set_hooks(&mut *t.sc, &hooks) };
    assert!(t.play(0, 0));
    let past_row_3_of_pattern_0 = 60;
    while t.calls() < past_row_3_of_pattern_0 {
        t.pass();
        t.block_silent();
    }
    let got = unsafe { (*std::ptr::addr_of!(TOLD)).clone() };
    let f = SONG_LOCK_THUMP - SONG_LOCK_AGE;
    assert_eq!(got, vec![(f, 90), (f, -1)]);
}

#[test]
fn a_pattern_boundary_with_five_locks_on_both_first_rows_keeps_all_ten() {
    let p0 = vec![row(0x60 + 36, 1), REST, REST, REST, REST, REST, REST, REST];
    let p1 = vec![row(0x60 + 24, 1), REST, REST, REST, REST, REST, REST, REST];
    let p2 = vec![row(0x60 + 19, 1), REST, REST, REST, REST, REST, REST, REST];
    let mut spec = SngSpec::new();
    spec.orders = vec![vec![(vec![0, 1], 0), (vec![2], 0), (vec![2], 0)]];
    let mut ins = [0u8; 25];
    ins[..9].copy_from_slice(&[0x09, 0xa0, 1, 1, 0, 0, 0, 2, 0x09]);
    spec.instr = vec![ins];
    spec.tables = vec![
        vec![(0x41, 0x00), (0xff, 0x00)],
        vec![(0x88, 0x00), (0xff, 0x00)],
        vec![],
        vec![],
    ];
    spec.patterns = vec![p0, p1, p2]
        .into_iter()
        .map(|p| (p, [0xff, 0, 0, 0]))
        .collect();
    let mut s = Song::host_from(&spec.encode());
    for (p, v) in [
        (0u32, [100u32, 3, 1, 1, 0x111]),
        (1, [1500, 9, 2, 0, 0x555]),
    ] {
        for (param, value) in [
            SONG_LOCK_CUTOFF,
            SONG_LOCK_RESONANCE,
            SONG_LOCK_FILTER_MODE,
            SONG_LOCK_ROUTE,
            SONG_LOCK_PULSE,
        ]
        .into_iter()
        .zip(v)
        {
            put(&mut s, p, 0, param, value);
        }
    }
    let mut t = Transport::new(&mut s);
    assert!(t.play(0, 0));
    let mut seen = 0;
    while t.calls() < 200 {
        t.pass();
        let c = t.calls();
        t.block_silent();
        if t.calls() != c && t.sc.row_pat[0] == 1 && t.sc.row_row[0] == 0 {
            assert_eq!(t.sc.lock_n[0], 5, "pattern 1's row 0: its five locks");
            assert_eq!(t.chip.fc, 1500);
            assert_eq!(t.chip.osc[0].pw, 0x555, "its PULSE");
            assert_eq!(
                t.chip.routing & 1,
                0,
                "its ROUTE: voice 1 out of the filter"
            );
            assert_eq!(
                (t.chip.res, t.chip.mode_vol >> 4 & 7),
                (9, 2),
                "its RESONANCE and MODE"
            );
            seen += 1;
        }
    }
    assert!(seen > 3, "{seen} calls on pattern 1's row 0");
}

#[test]
fn changing_a_lock_while_an_edit_is_pending_waits() {
    let mut s = song();
    put(&mut s, 0, 5, SONG_LOCK_CUTOFF, 500);
    let p = s.ptr_mut();
    let mut e = gt2_edit::default();
    assert_eq!(unsafe { gt2_pattern_insert_row(p, 0, 3, &mut e) }, GT2_OK);
    let pending = -(GT2_ERR_PENDING as i32);
    assert_eq!(
        unsafe { song_lock_put(p, 0, 5, SONG_LOCK_CUTOFF, 600) },
        pending,
        "in place"
    );
    assert_eq!(
        unsafe { song_lock_put(p, 0, 6, SONG_LOCK_CUTOFF, 600) },
        pending,
        "added"
    );
    assert_eq!(
        unsafe { song_lock_put(p, 0, 5, SONG_LOCK_CUTOFF, 500) },
        0,
        "the same value: nothing to change"
    );
    unsafe { gt2_edit_commit(p, &e) };
    assert_eq!(
        locks(&s),
        vec![(0, 6, 0, 500)],
        "the lock moved with its row"
    );
    put(&mut s, 0, 6, SONG_LOCK_CUTOFF, 600);
    assert_eq!(locks(&s), vec![(0, 6, 0, 600)]);
}

#[test]
fn a_row_that_starts_during_an_edits_look_ahead_is_resolved_after_it() {
    let mut s = song();
    put(&mut s, 0, 4, SONG_LOCK_PULSE, 0x777);
    let mut t = Transport::new(&mut s);
    assert!(t.play(0, 0));
    let mut guard = 0;
    while !(t.sc.row_pat[0] == 0 && t.sc.row_row[0] == 2) {
        t.pass();
        t.block_silent();
        guard += 1;
        assert!(guard < 10_000);
    }
    t.pass();
    t.sc.lock_edit_seq = t.sc.applied.wrapping_add(1000);
    while t.sc.row_row[0] != 3 {
        t.block_silent();
    }
    t.pass();
    t.sc.lock_edit_seq = 0;
    let mut locked = 0;
    while t.sc.row_row[0] != 5 {
        t.pass();
        let c = t.calls();
        t.block_silent();
        if t.calls() != c && t.sc.row_row[0] == 4 {
            assert_eq!(t.chip.osc[0].pw, 0x777, "row 4's lock");
            locked += 1;
        }
    }
    assert!(locked > 0);
}

#[test]
fn a_chip_swapped_on_a_locked_row_gets_the_locked_registers_at_once() {
    let mut s = song();
    put(&mut s, 0, 3, SONG_LOCK_CUTOFF, 1234);
    put(&mut s, 0, 3, SONG_LOCK_PULSE, 0x321);
    let mut t = Transport::new(&mut s);
    assert!(t.play(0, 0));
    let mut guard = 0;
    while !(t.sc.row_pat[0] == 0 && t.sc.row_row[0] == 3 && t.chip.fc == 1234) {
        t.pass();
        t.block_silent();
        guard += 1;
        assert!(guard < 10_000);
    }
    let mut fresh = Box::<sid>::default();
    unsafe {
        sid_init(&mut *fresh, SID_MODEL_6581, SID_CLOCK_PAL, SAMPLE_RATE);
        song_ctl_chip_swapped((&mut *t.sc as *mut song_ctl).cast(), 0, &mut *fresh);
    }
    assert_eq!(fresh.fc, 1234, "the locked cutoff");
    assert_eq!(fresh.osc[0].pw, 0x321, "the locked pulse");
    assert_eq!(fresh.mode_vol, t.chip.mode_vol);
    for v in 1..3 {
        assert_eq!(fresh.osc[v].pw, t.chip.osc[v].pw, "voice {v}: the song's");
    }
}

#[test]
fn a_chance_is_a_lock_that_round_trips_and_leaves_the_gt2_bytes_alone() {
    let mut s = song();
    let plain = s.write(false);
    put(&mut s, 0, 4, SONG_LOCK_CHANCE, 50);
    put(&mut s, 0, 4, SONG_LOCK_CUTOFF, 900);
    put(&mut s, 1, 0, SONG_LOCK_CHANCE, 0);
    assert_eq!(s.write(false), plain, "the GT2 part is what it was");
    let want = vec![
        (0, 4, SONG_LOCK_CUTOFF as u8, 900),
        (0, 4, SONG_LOCK_CHANCE as u8, 50),
        (1, 0, SONG_LOCK_CHANCE as u8, 0),
    ];
    assert_eq!(locks(&s), want);
    let file = s.write(true);
    assert_eq!(
        file[..plain.len()],
        plain[..],
        "GoatTracker's part first, unchanged"
    );
    let mut back = Song::host();
    assert_eq!(back.read(&file, 0).unwrap().msg, "");
    assert_eq!(locks(&back), want);
    assert_eq!(stream_load(&mut Song::host(), &file), (1, String::new()));
    assert_eq!(
        unsafe { song_lock_put(s.ptr_mut(), 0, 4, SONG_LOCK_CHANCE, 101) },
        -1,
        "past 100"
    );
    assert_eq!(
        unsafe { song_lock_remove(s.ptr_mut(), 0, 4, SONG_LOCK_CHANCE) },
        1
    );
}

#[test]
fn a_chance_past_100_is_dropped_with_its_chunk_as_any_bad_lock_is() {
    let mut s = song();
    put(&mut s, 0, 4, SONG_LOCK_CHANCE, 50);
    lock_records(&mut s)[3..5].copy_from_slice(&101u16.to_le_bytes());
    let file = s.write(true);
    let mut back = Song::host();
    assert_eq!(back.read(&file, 0).unwrap().msg, "SNG: LOCKS DROPPED");
    assert!(locks(&back).is_empty());
    let mut streamed = Song::host();
    assert_eq!(
        stream_load(&mut streamed, &file),
        (1, "SNG: LOCKS DROPPED".into())
    );
}

#[test]
fn the_roll_is_seedable_and_a_chance_of_c_plays_about_c_in_100() {
    let rolls = |seed: u32, c: u32| -> Vec<bool> {
        (0..40_000)
            .map(|n| unsafe { song_chance_plays(seed, n, c) } != 0)
            .collect()
    };
    assert_eq!(rolls(5, 40), rolls(5, 40), "the same seed, the same passes");
    assert_ne!(rolls(5, 40), rolls(6, 40), "another seed, other passes");
    assert!(rolls(9, 0).iter().all(|&p| !p), "0 never plays");
    assert!(rolls(9, 100).iter().all(|&p| p), "100 always plays");
    for c in [10u32, 25, 50, 75, 90] {
        let r = rolls(1234, c);
        let got = r.iter().filter(|&&p| p).count() as f64 / r.len() as f64 * 100.0;
        assert!((got - f64::from(c)).abs() < 1.0, "{c}%: played {got:.2}%");
        if c == 50 {
            let longest = r.chunk_by(|a, b| a == b).map(<[bool]>::len).max().unwrap();
            assert!(longest < 24, "a run of {longest}");
        }
    }
}

fn row_played_per_pass(s: &mut Song, seed: u32, row: u8, passes: usize) -> Vec<bool> {
    let mut t = Transport::new(s);
    t.sc.chance_seed = seed;
    assert!(t.play(0, 0));
    let mut out = Vec::new();
    while out.len() < passes {
        t.pass();
        t.block_silent();
        for e in t.events() {
            if (e.flags >> 5) & 3 == 0 && e.pattern == 0 && e.row == row {
                let f = e.flags & 0x1f;
                if f & GT2_EV_ROW as u8 != 0 {
                    out.push(f & GT2_EV_NOTE as u8 != 0);
                }
            }
        }
        assert!(t.calls() < 100_000, "the song stalled");
    }
    out.truncate(passes);
    out
}

#[test]
fn a_step_with_a_chance_plays_by_its_roll_and_the_player_otherwise_plays_as_ever() {
    let mut s = song();
    assert!(
        row_played_per_pass(&mut s, 1, 4, 20).iter().all(|&p| p),
        "no chance: always"
    );
    put(&mut s, 0, 4, SONG_LOCK_CHANCE, 100);
    assert!(
        row_played_per_pass(&mut s, 1, 4, 20).iter().all(|&p| p),
        "100: always"
    );
    put(&mut s, 0, 4, SONG_LOCK_CHANCE, 0);
    assert!(
        row_played_per_pass(&mut s, 1, 4, 30).iter().all(|&p| !p),
        "0: never"
    );
    assert!(
        row_played_per_pass(&mut s, 1, 0, 30).iter().all(|&p| p),
        "another step is not touched"
    );
    put(&mut s, 0, 4, SONG_LOCK_CHANCE, 50);
    let a = row_played_per_pass(&mut s, 77, 4, 300);
    assert_eq!(
        a,
        row_played_per_pass(&mut s, 77, 4, 300),
        "the same seed: the same passes"
    );
    assert_ne!(
        a,
        row_played_per_pass(&mut s, 78, 4, 300),
        "another seed: other passes"
    );
    let n = a.iter().filter(|&&p| p).count();
    assert!((110..=190).contains(&n), "{n} of 300 at 50%");
}

#[test]
fn the_main_loop_tells_the_player_the_steps_that_lose_their_roll() {
    let mut s = song();
    put(&mut s, 0, 4, SONG_LOCK_CHANCE, 0);
    let mut t = Transport::new(&mut s);
    assert!(t.play(0, 0));
    let mut skipped_rows = 0;
    while t.calls() < 400 {
        t.pass();
        t.block_silent();
        if t.sc.player.chn[0].skip[0] != 0 || t.sc.player.chn[0].skip[1] != 0 {
            skipped_rows += 1;
        }
    }
    assert!(skipped_rows > 0, "the main loop told the player");
}

const HELD: [(u32, u32); 5] = [
    (SONG_LOCK_CUTOFF, 1234),
    (SONG_LOCK_RESONANCE, 9),
    (SONG_LOCK_FILTER_MODE, 2),
    (SONG_LOCK_ROUTE, 1),
    (SONG_LOCK_PULSE, 0x321),
];

fn held(t: &mut Transport, ch: u32, locks: &[(u32, u32)]) {
    let bytes: Vec<u8> = locks
        .iter()
        .flat_map(|&(p, v)| [p as u8, v as u8, (v >> 8) as u8])
        .collect();
    assert_eq!(
        unsafe { song_ctl_held(&mut *t.sc, ch, bytes.as_ptr(), locks.len() as u32) },
        1
    );
}

fn locked_regs(t: &Transport) -> (u32, u8, u8, u8, u32, u32, (u8, u8)) {
    (
        t.chip.fc,
        t.chip.res,
        t.chip.mode_vol >> 4 & 7,
        t.chip.routing & 1,
        t.chip.osc[0].pw,
        t.chip.osc[0].freq,
        (t.chip.osc[0].control, t.chip.env[0].sustain),
    )
}

#[test]
fn a_held_steps_audition_plays_its_row_as_the_sequencer_does() {
    audition_plays_as_the_row(&HELD, None);
}

#[test]
fn a_held_steps_audition_has_its_accent_and_its_waveform_set() {
    const TRIANGLE: u8 = 0x11;
    let accented = [HELD[0], HELD[1], (SONG_LOCK_ACCENT, 1)];
    audition_plays_as_the_row(&accented, None);
    audition_plays_as_the_row(&[HELD[0]], Some(TRIANGLE));
}

fn audition_plays_as_the_row(locks: &[(u32, u32)], set: Option<u8>) {
    let mut s = song();
    for &(p, v) in locks {
        put(&mut s, 0, 0, p, v);
    }
    if let Some(wave) = set {
        let cell = [(GT2_FIRSTNOTE + 36) as u8, 1, 7, wave];
        let mut edit = gt2_edit::default();
        unsafe {
            assert_eq!(
                gt2_set_row(s.ptr_mut(), 0, 0, cell.as_ptr(), &mut edit),
                GT2_OK
            );
            gt2_edit_apply(s.ptr_mut(), &edit);
        }
    }
    let mut t = Transport::new(&mut s);
    assert!(t.play(0, 0));
    let mut row = Vec::new();
    while row.len() < 6 {
        let c = t.calls();
        t.pass();
        t.block_silent();
        if t.calls() != c && t.sc.row_pat[0] == 0 && t.sc.row_row[0] == 0 {
            row.push(locked_regs(&t));
        }
    }
    assert!(row[0].0 >= HELD[0].1, "the row plays its locks");

    let mut song_without_locks = song();
    let mut t = Transport::new(&mut song_without_locks);
    assert!(t.audition());
    assert!(t.run_until(400, |t| t.jam_ready()));
    held(&mut t, 0, locks);
    let wave = u32::from(set.unwrap_or(0)) << SONG_JAM_WAVE_SHIFT;
    assert!(t.jam(0, 36, 1 | wave));
    let mut heard = Vec::new();
    let mut guard = 0;
    while heard.len() < 6 {
        let c = t.calls();
        t.pass();
        t.block_silent();
        if t.calls() != c && (!heard.is_empty() || t.chip.env[0].gate != 0) {
            heard.push(locked_regs(&t));
        }
        guard += 1;
        assert!(guard < 10_000);
    }
    assert_eq!(heard, row, "the held step sounds as its row");
}

#[test]
fn a_held_steps_locks_go_at_its_release_and_leave_the_next_rows_alone() {
    let run = |hold: bool| {
        let mut s = song();
        put(&mut s, 0, 3, SONG_LOCK_CUTOFF, 900);
        let mut t = Transport::new(&mut s);
        assert!(t.play(0, 0));
        let mut out = Vec::new();
        let mut pins = Vec::new();
        while t.calls() < 120 {
            let c = t.calls();
            if hold && c == 8 {
                held(&mut t, 0, &[(SONG_LOCK_CUTOFF, 1500)]);
            }
            if hold && c == 30 {
                held(&mut t, 0, &[]);
            }
            t.pass();
            t.block_silent();
            if t.calls() != c {
                out.push((t.chip.fc, t.sc.row_row[0]));
                pins.push(t.sc.lock_pin);
            }
        }
        (out, pins)
    };
    let (plain, _) = run(false);
    let (got, pins) = run(true);
    assert!(
        plain.iter().any(|&(fc, r)| r == 3 && fc == 900),
        "row 3's own lock plays"
    );
    for k in 0..plain.len() {
        let (fc, r) = got[k];
        if (10..30).contains(&k) {
            assert_eq!(fc, 1500, "call {k}, row {r}: the held step's cutoff");
            assert_eq!(pins[k], 1, "call {k}: pinned");
        } else if k >= 32 {
            assert_eq!(
                got[k], plain[k],
                "call {k}: the song's own after the release"
            );
            assert_eq!(pins[k], 0, "call {k}: unpinned");
        }
    }
    assert!(
        got[32..].iter().any(|&(fc, r)| r == 3 && fc == 900),
        "a later row 3 plays its own lock"
    );
}

fn per_call(s: &mut Song, calls: u32) -> Vec<(u32, u8, u32, u8, u8, u8, u8)> {
    let mut t = Transport::new(s);
    assert!(t.play(0, 0));
    let mut out = Vec::new();
    while t.calls() < calls {
        t.pass();
        let c = t.calls();
        t.block_silent();
        if t.calls() != c {
            out.push((
                t.chip.fc,
                t.chip.res,
                t.chip.osc[0].freq,
                t.chip.env[0].gate,
                t.sc.row_row[0],
                t.sc.shadow[6] >> 4,
                t.chip.env[0].sustain >> 4,
            ));
        }
    }
    out
}

#[test]
fn an_accent_lifts_its_rows_cutoff_resonance_and_sustain_and_only_its_row() {
    let base = per_call(&mut song(), 120);
    let mut s = song();
    put(&mut s, 0, 4, SONG_LOCK_ACCENT, 1);
    let got = per_call(&mut s, 120);
    let mut accented = 0;
    for (k, (g, b)) in got.iter().zip(&base).enumerate() {
        if g.4 == 4 {
            assert_eq!(
                g.0,
                (b.0 + SONG_ACCENT_CUTOFF).min(2047),
                "call {k}: the cutoff up"
            );
            assert_eq!(
                u32::from(g.1),
                (u32::from(b.1) + SONG_ACCENT_RESONANCE).min(15)
            );
            assert_eq!(g.5, b.5, "the shadow keeps the song's sustain");
            assert_eq!(g.6, FULL_SUSTAIN, "call {k}: the chip at full sustain");
            accented += 1;
        } else {
            assert_eq!(
                (g.0, g.1),
                (b.0, b.1),
                "call {k}: row {} the song's own",
                g.4
            );
        }
    }
    assert!(accented > 3);
}

const FULL_SUSTAIN: u8 = 0xf;

#[test]
fn a_step_that_slides_and_is_accented_keeps_the_accents_full_sustain() {
    let mut s = song();
    put(&mut s, 0, 2, SONG_LOCK_SLIDE, 1);
    put(&mut s, 0, 2, SONG_LOCK_ACCENT, 1);
    let got = per_call(&mut s, 60);
    let row = got.iter().filter(|c| c.4 == 2).collect::<Vec<_>>();
    assert!(row.len() > 3);
    for c in row {
        assert_eq!(
            c.6, FULL_SUSTAIN,
            "the accented row slides at full sustain: {c:?}"
        );
    }
}

#[test]
fn a_slide_holds_the_gate_into_the_next_note_and_glides_to_its_pitch() {
    let plain = per_call(&mut song(), 60);
    let gated = |v: &[(u32, u8, u32, u8, u8, u8, u8)], row: u8| {
        v.iter().filter(|c| c.4 == row).all(|c| c.3 == 1)
    };
    assert!(
        !gated(&plain, 3),
        "without a slide the hard restart lets the gate go before row 4"
    );
    let mut s = song();
    put(&mut s, 0, 2, SONG_LOCK_SLIDE, 1);
    let got = per_call(&mut s, 60);
    for row in 2..4 {
        assert!(gated(&got, row), "row {row}: the gate stays on");
    }
    let first = got.iter().position(|c| c.4 == 4).unwrap();
    let (from, to) = (plain[first - 1].2, plain[first + 6].2);
    let steps: Vec<u32> = got[first..first + SONG_GLIDE_FRAMES as usize + 1]
        .iter()
        .map(|c| c.2)
        .collect();
    assert!(from < to, "row 4's note is higher");
    assert!(
        steps.windows(2).all(|w| w[0] <= w[1]),
        "a rising glide: {steps:?}"
    );
    let between = steps.iter().filter(|&&f| f > from && f < to).count();
    assert!(
        between >= 2,
        "the pitch passes between the notes, the player's note a frame after its row: {steps:?}"
    );
    assert_eq!(
        *steps.last().unwrap(),
        to,
        "at the new note after the glide"
    );
}
