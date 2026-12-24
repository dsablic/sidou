// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use sidou_sys::*;
use sidou_tests::asid::{Asid, Receiver, CONTROLS, REGISTERS, VOLUME};
use sidou_tests::song::*;
use sidou_tests::transport::*;

const SONG: &str = "dojo.sng";
const PLAYED_CALLS: u32 = 1_500;
const SOUNDING_CALLS: u32 = 100;
const MISSED_CALLS: u32 = 10;

struct Rig {
    _song: Song,
    t: Transport,
    out: Box<asid_out>,
    listener: Receiver,
    heard: Box<sid>,
}

fn example(name: &str) -> Vec<u8> {
    let found = gt2_ref::examples().into_iter().find(|(n, _)| n == name);
    found.expect("one of GoatTracker's examples").1
}

fn fresh_chip() -> Box<sid> {
    let mut chip = Box::<sid>::default();
    unsafe { sid_init(&mut *chip, SID_MODEL_6581, SID_CLOCK_PAL, SAMPLE_RATE) };
    chip
}

impl Rig {
    fn playing(sng: &[u8]) -> Rig {
        let mut song = Song::host_from(sng);
        let mut t = Transport::new(&mut song);
        assert!(t.play(0, 0));
        Rig {
            _song: song,
            t,
            out: Box::default(),
            listener: Receiver::default(),
            heard: fresh_chip(),
        }
    }

    fn playing_now(&self) -> bool {
        self.t.sc.isr_playing != 0
    }

    fn message(&mut self) -> Option<Vec<u8>> {
        let mut msg = [0u8; ASID_OUT_MESSAGE_MAX as usize];
        let playing = i32::from(self.playing_now());
        let n = unsafe { asid_out_message(&mut *self.out, playing, msg.as_mut_ptr()) };
        (n != 0).then(|| msg[..n as usize].to_vec())
    }

    fn listen(&mut self) {
        while let Some(msg) = self.message() {
            if let Asid::Registers(writes) = self.listener.take(&msg) {
                for (register, value) in writes {
                    unsafe { sid_write(&mut *self.heard, register as u8, value) };
                }
            }
        }
    }

    fn block(&mut self, listening: bool) -> ([i16; BLOCK], [i16; BLOCK]) {
        let (mut ours, mut theirs) = ([0i16; BLOCK], [0i16; BLOCK]);
        self.t.pass();
        unsafe {
            song_ctl_block(&mut *self.t.sc, &mut *self.t.chip);
            let at = song_ctl_due(&*self.t.sc, BLOCK as u32) as usize;
            sid_render(&mut *self.t.chip, ours.as_mut_ptr(), at as u32);
            sid_render(&mut *self.heard, theirs.as_mut_ptr(), at as u32);
            if at < BLOCK {
                song_ctl_call(&mut *self.t.sc);
                asid_out_take(&mut *self.out, &*self.t.chip);
                if listening {
                    self.listen();
                }
            }
            let rest = (BLOCK - at) as u32;
            sid_render(&mut *self.t.chip, ours[at..].as_mut_ptr(), rest);
            sid_render(&mut *self.heard, theirs[at..].as_mut_ptr(), rest);
            song_ctl_block_end(&mut *self.t.sc, [0i16; BLOCK].as_mut_ptr(), BLOCK as u32);
        }
        (ours, theirs)
    }

    fn calls(&mut self, n: u32, listening: bool) {
        let until = self.t.calls() + n;
        while self.t.calls() < until {
            self.block(listening);
        }
    }

    fn chip(&self) -> [u8; REGISTERS] {
        let mut r = [0u8; REGISTERS];
        unsafe { sid_registers(&*self.t.chip, r.as_mut_ptr()) };
        r
    }

    fn assert_in_step(&self, what: &str) {
        assert!(
            self.listener.holds(&self.chip()),
            "{what}: the listener has {:02x?}, the chip {:02x?}",
            self.listener.registers,
            self.chip()
        );
    }
}

#[test]
fn a_chip_given_only_the_messages_sounds_every_example_song_sample_for_sample() {
    for (name, sng) in gt2_ref::examples() {
        let mut r = Rig::playing(&sng);
        let mut peak = 0;
        while r.t.calls() < PLAYED_CALLS && (r.t.calls() == 0 || r.playing_now()) {
            let call = r.t.calls();
            let (ours, theirs) = r.block(true);
            peak = peak.max(ours.iter().map(|v| i32::from(*v).abs()).max().unwrap());
            assert!(ours == theirs, "{name}: differs after call {call}");
        }
        assert!(peak > 1_000, "{name} is silent: nothing was compared");
    }
}

#[test]
fn a_song_starts_with_a_start_message_and_every_register() {
    let mut r = Rig::playing(&example(SONG));
    r.calls(1, true);
    let [Asid::Start, Asid::Registers(first)] = &r.listener.heard[..] else {
        panic!("{:?}", r.listener.heard);
    };
    assert_eq!(first.len(), REGISTERS);
}

#[test]
fn a_frame_carries_only_the_registers_that_changed() {
    let mut r = Rig::playing(&example(SONG));
    r.calls(1, true);
    let mut before = r.chip();
    for _ in 0..ASID_OUT_FULL_EVERY / 2 {
        r.listener.heard.clear();
        r.calls(1, true);
        let now = r.chip();
        let changed = (0..REGISTERS).filter(|&g| now[g] != before[g]).count();
        let sent: usize = r
            .listener
            .heard
            .iter()
            .map(|m| match m {
                Asid::Registers(writes) => writes.len(),
                m => panic!("{m:?} while the song plays"),
            })
            .sum();
        assert_eq!(sent, changed);
        before = now;
    }
}

#[test]
fn a_muted_voice_is_silent_for_the_listener_too() {
    let mut r = Rig::playing(&example(SONG));
    r.calls(SOUNDING_CALLS, true);
    assert!(r.t.mute(0b010));
    let mut gated = 0;
    r.calls(2, true);
    for _ in 0..SOUNDING_CALLS {
        r.calls(1, true);
        r.assert_in_step("muted");
        assert_eq!(r.listener.registers[CONTROLS[1]].unwrap() & 1, 0);
        gated += r.t.sc.shadow[CONTROLS[1]] & 1;
    }
    assert!(gated > 0, "the muted voice never played: nothing was shown");
}

#[test]
fn frames_nobody_took_are_made_good_by_the_next_one() {
    let mut r = Rig::playing(&example(SONG));
    r.calls(SOUNDING_CALLS, true);
    for _ in 0..20 {
        r.calls(MISSED_CALLS, false);
        r.listen();
        r.calls(1, true);
        r.assert_in_step("after the missed frames");
    }
}

#[test]
fn a_listener_that_comes_late_has_every_register_within_a_full_frames_wait() {
    let mut r = Rig::playing(&example(SONG));
    r.calls(SOUNDING_CALLS, true);
    r.listener = Receiver::default();
    r.calls(ASID_OUT_FULL_EVERY, true);
    r.assert_in_step("late");
}

#[test]
fn a_stop_closes_the_gates_and_the_volume_and_says_so() {
    let mut r = Rig::playing(&example(SONG));
    r.calls(SOUNDING_CALLS, true);
    r.listener.heard.clear();
    assert!(r.t.stop());
    while r.playing_now() {
        r.block(false);
    }
    r.listen();
    assert_eq!(r.listener.heard.last(), Some(&Asid::Stop));
    for control in CONTROLS {
        assert_eq!(r.listener.registers[control].unwrap() & 1, 0);
    }
    assert_eq!(r.listener.registers[VOLUME].unwrap() & 0x0f, 0);
    r.block(true);
    assert_eq!(r.message(), None, "nothing after the stop");

    r.listener = Receiver::default();
    assert!(r.t.resume());
    r.calls(1, true);
    assert_eq!(r.listener.heard[0], Asid::Start);
    r.assert_in_step("going on");
}

#[test]
fn a_link_that_was_gone_begins_again_with_a_start_and_every_register() {
    let mut r = Rig::playing(&example(SONG));
    r.calls(SOUNDING_CALLS, true);
    unsafe { asid_out_unplugged(&mut *r.out) };
    r.listener = Receiver::default();
    r.calls(1, true);
    assert_eq!(r.listener.heard[0], Asid::Start);
    r.assert_in_step("plugged in again");
}

#[test]
fn a_song_that_is_not_playing_sends_nothing() {
    let mut r = Rig::playing(&example(SONG));
    unsafe { asid_out_take(&mut *r.out, &*r.t.chip) };
    assert!(!r.playing_now());
    assert_eq!(r.message(), None);
}
