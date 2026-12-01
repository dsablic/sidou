// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use sidou_sys::*;
use sidou_tests::song::*;
use sidou_tests::transport::*;

const PATTERN_ROWS: usize = 24;
const ENTRIES: usize = 3;
const BAR_ROWS: u32 = 16;
const COMPARED_CALLS: u32 = 300;
const LOCKED_CUTOFF: u32 = 1234;
const BLOCK_LIMIT: usize = 200_000;

fn pattern(base: u8) -> Vec<[u8; 4]> {
    (0..PATTERN_ROWS)
        .map(|r| {
            if r % 4 == 0 {
                row(0x60 + base + r as u8 / 4, 1)
            } else {
                REST
            }
        })
        .collect()
}

fn queue_song() -> Song {
    let mut s = SngSpec::new();
    let entries: Vec<u8> = (0..ENTRIES as u8).collect();
    s.orders = vec![(0..3u8)
        .map(|ch| (entries.iter().map(|e| e + ch * ENTRIES as u8).collect(), 0))
        .collect()];
    let mut ins = [0u8; 25];
    ins[..9].copy_from_slice(&[0x09, 0xa0, 1, 0, 0, 0, 0, 2, 0x09]);
    s.instr = vec![ins];
    s.tables = vec![vec![(0x41, 0x00), (0xff, 0x00)], vec![], vec![], vec![]];
    s.patterns = (0..3 * ENTRIES as u8)
        .map(|p| (pattern(12 + 5 * p), [0xff, 0, 0, 0]))
        .collect();
    let mut song = Song::host_from(&s.encode());
    for p in 0..ENTRIES as u32 {
        assert_eq!(
            unsafe { song_lock_put(song.ptr_mut(), p, 0, SONG_LOCK_CUTOFF, LOCKED_CUTOFF + p) },
            0
        );
    }
    song
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct RowStart {
    call: u32,
    order_pos: u8,
    row: u8,
}

#[derive(Default)]
struct Heard {
    rows: Vec<RowStart>,
    states: BTreeMap<u32, (Vec<u8>, u32)>,
}

struct Played {
    _song: Box<Song>,
    t: Transport,
    voice: u32,
    heard: Heard,
}

impl Played {
    fn from(pos: u32, voice: u32) -> Played {
        let mut song = Box::new(queue_song());
        let mut t = Transport::new(&mut song);
        assert!(t.play(0, pos));
        Played {
            _song: song,
            t,
            voice,
            heard: Heard::default(),
        }
    }

    fn step(&mut self) {
        self.t.pass();
        let before = self.t.calls();
        self.t.block_silent();
        if self.t.calls() != before {
            self.heard
                .states
                .insert(before, (player_state(&self.t.sc.player), self.t.chip.fc));
        }
        for e in self.t.events() {
            if starts_a_row_on(&e, self.voice) {
                self.heard.rows.push(RowStart {
                    call: u32::from(e.frame),
                    order_pos: e.order_pos,
                    row: e.row,
                });
            }
        }
    }

    fn until(&mut self, mut done: impl FnMut(&Played) -> bool) {
        for _ in 0..BLOCK_LIMIT {
            if done(self) {
                return;
            }
            self.step();
        }
        panic!("the song never got there");
    }

    fn row_start(&self, pick: impl Fn(&RowStart) -> bool) -> RowStart {
        *self
            .heard
            .rows
            .iter()
            .find(|r| pick(r))
            .expect("the row started")
    }
}

fn starts_a_row_on(e: &song_event, voice: u32) -> bool {
    u32::from(e.flags) & GT2_EV_ROW != 0 && u32::from(e.flags >> 5) == voice
}

struct Twin {
    queued: Played,
    plain: Played,
}

impl Twin {
    fn at_row(voice: u32, order_pos: u8, row: u8) -> Twin {
        let mut tw = Twin {
            queued: Played::from(0, voice),
            plain: Played::from(0, voice),
        };
        tw.until(|tw| {
            tw.plain
                .heard
                .rows
                .last()
                .is_some_and(|r| r.order_pos == order_pos && r.row == row)
        });
        tw
    }

    fn step(&mut self) {
        self.queued.step();
        self.plain.step();
        assert_eq!(self.queued.t.calls(), self.plain.t.calls(), "one clock");
    }

    fn until(&mut self, mut done: impl FnMut(&Twin) -> bool) {
        for _ in 0..BLOCK_LIMIT {
            if done(self) {
                return;
            }
            self.step();
        }
        panic!("the twins never got there");
    }

    fn calls(&mut self, n: u32) {
        let until = self.plain.t.calls() + n;
        self.until(|tw| tw.plain.t.calls() >= until);
    }

    fn queue(&mut self, pos: u32, bar_rows: u32) {
        let voice = self.queued.voice;
        assert!(self.queued.t.queue(pos, voice, bar_rows));
        assert_eq!(self.queued.t.queued(), pos, "queued and shown");
    }
}

fn the_queued_entry_from_its_row_0(pos: u32, voice: u32) -> Played {
    let mut r = Played::from(pos, voice);
    r.until(|r| r.heard.rows.first().is_some_and(|s| s.row == 0));
    let first = r.heard.rows[0].call;
    r.until(|r| r.t.calls() > first + 2 * COMPARED_CALLS);
    r
}

fn assert_lands_on(tw: &mut Twin, pos: u32, bar_end: RowStart) {
    let voice = tw.queued.voice;
    tw.until(|tw| tw.plain.t.calls() > bar_end.call + COMPARED_CALLS + 1);
    let before: Vec<RowStart> = tw
        .plain
        .heard
        .rows
        .iter()
        .copied()
        .filter(|r| r.call < bar_end.call)
        .collect();
    let queued_before: Vec<RowStart> = tw
        .queued
        .heard
        .rows
        .iter()
        .copied()
        .filter(|r| r.call < bar_end.call)
        .collect();
    assert_eq!(
        queued_before, before,
        "the song plays on as it was until the bar's end"
    );
    let landed = tw.queued.row_start(|r| r.call >= bar_end.call);
    assert_eq!(
        landed,
        RowStart {
            call: bar_end.call,
            order_pos: pos as u8,
            row: 0
        },
        "entry {pos:02X}'s row 0 on the call the plain song starts row {:02X}",
        bar_end.row
    );
    assert_eq!(tw.queued.t.queued(), SONG_QUEUE_NONE, "the queue is spent");
    let reference = the_queued_entry_from_its_row_0(pos, voice);
    let first = reference.heard.rows[0].call;
    for k in 0..COMPARED_CALLS {
        let got = &tw.queued.heard.states[&(bar_end.call + k)];
        let want = &reference.heard.states[&(first + k)];
        assert!(
            got == want,
            "{k} calls after the bar: every voice plays entry {pos:02X} as PLAY from it does"
        );
    }
    assert_eq!(
        tw.queued.heard.states[&bar_end.call].1,
        LOCKED_CUTOFF + pos,
        "voice 1's queued pattern's row 0 lock on its first call"
    );
}

fn plain_bar_end(tw: &mut Twin, bar_rows: u32) -> RowStart {
    let from = tw.plain.t.calls();
    tw.until(|tw| {
        tw.plain
            .heard
            .rows
            .iter()
            .any(|r| r.call > from && u32::from(r.row) % bar_rows == 0)
    });
    tw.plain
        .row_start(|r| r.call > from && u32::from(r.row) % bar_rows == 0)
}

struct Case {
    name: &'static str,
    voice: u32,
    at: (u8, u8),
    pos: u32,
    bar_rows: u32,
    bar_end_row: u8,
}

const CASES: [Case; 3] = [
    Case {
        name: "the bar's end",
        voice: 0,
        at: (0, 5),
        pos: 2,
        bar_rows: BAR_ROWS,
        bar_end_row: 16,
    },
    Case {
        name: "the pattern's end before the bar's",
        voice: 1,
        at: (0, 18),
        pos: 2,
        bar_rows: BAR_ROWS,
        bar_end_row: 0,
    },
    Case {
        name: "a bar of 4 rows on voice 3",
        voice: 2,
        at: (1, 9),
        pos: 0,
        bar_rows: 4,
        bar_end_row: 12,
    },
];

#[test]
fn a_queued_entry_starts_on_the_exact_call_of_the_bar_end_on_every_voice() {
    for c in &CASES {
        let mut tw = Twin::at_row(c.voice, c.at.0, c.at.1);
        tw.queue(c.pos, c.bar_rows);
        let bar_end = plain_bar_end(&mut tw, c.bar_rows);
        assert_eq!(
            bar_end.row, c.bar_end_row,
            "{}: the plain song's bar end",
            c.name
        );
        assert_lands_on(&mut tw, c.pos, bar_end);
    }
}

#[test]
fn a_second_queue_replaces_the_first_even_once_it_is_armed() {
    let mut tw = Twin::at_row(0, 0, 2);
    tw.queue(2, BAR_ROWS);
    tw.until(|tw| tw.queued.t.sc.armed != 0);
    tw.queue(1, BAR_ROWS);
    let bar_end = plain_bar_end(&mut tw, BAR_ROWS);
    assert_lands_on(&mut tw, 1, bar_end);
}

#[test]
fn the_clock_may_change_the_call_period_and_the_jump_still_lands_on_the_call() {
    let mut tw = Twin::at_row(0, 0, 3);
    tw.queue(1, BAR_ROWS);
    let slower = song_period {
        q: 1000,
        r: 0,
        den: 1,
    };
    assert!(tw.queued.t.period(slower) && tw.plain.t.period(slower));
    let bar_end = plain_bar_end(&mut tw, BAR_ROWS);
    assert_lands_on(&mut tw, 1, bar_end);
}

#[test]
fn a_seek_after_the_jump_fast_forwards_from_the_queued_entry() {
    let mut tw = Twin::at_row(0, 0, 5);
    tw.queue(2, BAR_ROWS);
    let bar_end = plain_bar_end(&mut tw, BAR_ROWS);
    tw.until(|tw| tw.queued.t.calls() > bar_end.call + 20);
    let q = &mut tw.queued;
    let target = q.t.calls() + 60;
    let handovers = q.t.sc.handovers;
    assert!(q.t.seek(target));
    q.until(|q| q.t.sc.handovers > handovers);
    q.until(|q| q.t.calls() > target + COMPARED_CALLS);
    let reference = the_queued_entry_from_its_row_0(2, 0);
    let first = reference.heard.rows[0].call;
    for c in target + 1..target + COMPARED_CALLS {
        assert!(
            q.heard.states[&c].0 == reference.heard.states[&(first + c - bar_end.call)].0,
            "call {c}: the seek lands where the queued entry would be"
        );
    }
}

#[test]
fn stop_drops_the_queue_and_continue_plays_on_where_it_was() {
    let mut tw = Twin::at_row(0, 0, 4);
    tw.queue(2, BAR_ROWS);
    tw.until(|tw| tw.queued.t.sc.armed != 0);
    assert!(tw.queued.t.stop() && tw.plain.t.stop());
    assert_eq!(
        tw.queued.t.queued(),
        SONG_QUEUE_NONE,
        "STOP drops the queue"
    );
    for _ in 0..50 {
        tw.step();
    }
    assert!(tw.queued.t.resume() && tw.plain.t.resume());
    let from = tw.plain.t.calls();
    tw.calls(2 * PATTERN_ROWS as u32 * 6);
    let after = |p: &Played| -> Vec<RowStart> {
        p.heard
            .rows
            .iter()
            .copied()
            .filter(|r| r.call >= from)
            .collect()
    };
    assert_eq!(
        after(&tw.queued),
        after(&tw.plain),
        "no jump after the stop"
    );
    assert!(!after(&tw.plain).is_empty());
}

#[test]
fn a_queue_needs_a_playing_song() {
    let mut p = Played::from(0, 0);
    assert!(!p.t.queue(1, 0, BAR_ROWS), "loading");
    p.until(|p| p.t.state() == SONG_PLAYING);
    assert!(!p.t.queue(1, 0, 0), "no bar");
    assert!(p.t.stop());
    assert!(!p.t.queue(1, 0, BAR_ROWS), "stopped");
}
