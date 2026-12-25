// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use sidou_sys::{sid_model, SID_MODEL_6581, SID_MODEL_8580};
use sidou_tests::psid::Player;
use sidou_tests::psid_fixtures::Psid;
use sidou_tests::render::{
    render_residfp, render_sidou, render_sidou_volume_heard, RegWrite, REF_SAMPLE_RATE,
};

const SAMPLES_A_FRAME: usize = 882;
const SETTLED: u32 = 50;
const SPACING: u32 = 10;
const MAX_LEVEL_DB: f64 = 1.0;
const QUIET: f64 = 0.02;
const FILTER_MODES: [u8; 8] = [0x00, 0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70];
const ROUTINGS: [u8; 5] = [0, 1, 3, 7, 15];

fn w(frame: u32, reg: u8, value: u8) -> RegWrite {
    RegWrite { frame, reg, value }
}

fn mean(x: &[f32]) -> f64 {
    x.iter().map(|&v| f64::from(v)).sum::<f64>() / x.len() as f64
}

fn step_at(x: &[f32], frame: u32) -> f64 {
    let at = frame as usize * SAMPLES_A_FRAME;
    mean(&x[at + 25..at + 45]) - mean(&x[at - 40..at])
}

fn a_voice(render: impl Fn(&[RegWrite], u32) -> Vec<f32>) -> f64 {
    let saw = [
        w(0, 0x18, 15),
        w(0, 0x01, 0x1d),
        w(0, 0x06, 0xf0),
        w(0, 0x04, 0x21),
    ];
    let x = render(&saw, 60);
    let x = &x[REF_SAMPLE_RATE as usize * 2 / 5..];
    let m = mean(x);
    (x.iter().map(|&v| (f64::from(v) - m).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
}

fn silent_chip_volume_steps(render: impl Fn(&[RegWrite], u32) -> Vec<f32>) -> Vec<f64> {
    let voice = a_voice(&render);
    let mut writes = vec![w(0, 0x16, 0x80)];
    let mut at = SETTLED;
    let mut steps = Vec::new();
    for mode in FILTER_MODES {
        for routing in ROUTINGS {
            writes.push(w(at - SPACING / 2, 0x18, mode));
            writes.push(w(at - SPACING / 2, 0x17, routing));
            writes.push(w(at, 0x18, mode | 15));
            steps.push(at);
            at += SPACING;
        }
    }
    let x = render(&writes, at);
    steps.iter().map(|&f| step_at(&x, f) / voice).collect()
}

fn a_silent_chips_volume_steps_match(model: sid_model) {
    let ours = silent_chip_volume_steps(|ws, n| render_sidou_volume_heard(model, ws, n));
    let reference = silent_chip_volume_steps(|ws, n| render_residfp(model, ws, n, true));
    for (i, (a, b)) in ours.iter().zip(&reference).enumerate() {
        let what = format!(
            "mode {:02x} routing {}: {a:.3}, reSIDfp {b:.3}",
            FILTER_MODES[i / ROUTINGS.len()],
            ROUTINGS[i % ROUTINGS.len()]
        );
        if b.abs() < 0.1 {
            assert!((a - b).abs() < 0.1, "{what}");
        } else {
            assert!((20.0 * (a / b).log10()).abs() < MAX_LEVEL_DB, "{what}");
        }
    }
}

#[test]
fn a_silent_chips_volume_steps_match_mos6581() {
    a_silent_chips_volume_steps_match(SID_MODEL_6581);
}

#[test]
fn a_silent_chips_volume_steps_match_csg8580() {
    a_silent_chips_volume_steps_match(SID_MODEL_8580);
}

#[test]
fn an_instruments_chip_stays_quiet_when_its_volume_is_set() {
    for model in [SID_MODEL_6581, SID_MODEL_8580] {
        let steps = silent_chip_volume_steps(|ws, n| render_sidou(model, ws, n));
        assert!(steps.iter().all(|s| s.abs() < QUIET), "{steps:?}");
    }
}

const TOGGLE_FROM_CALL_50: &str = "
inc <$10
lda <$10
cmp #50
bcc done
ldx #20
again:
txa
and #1
beq low
lda #15
low:
sta $d418
ldy #40
wait:
dey
bne wait
dex
bne again
lda #15
sta $d418
done:
rts
";

#[test]
fn a_tune_starts_and_stops_without_a_thump_and_its_samples_are_heard() {
    let init = "lda #0\nsta <$10\nlda #15\nsta $d418\nrts\n";
    let mut p = Player::new(&Psid::new(&[(0x1000, init), (0x1040, TOGGLE_FROM_CALL_50)]).bytes());
    assert!(p.play(1));
    let peak = |x: &[i16]| x.iter().map(|&v| i32::from(v).abs()).max().unwrap();
    p.run(200, 40);
    let (samples, _) = p.run(400, 40);
    assert!(peak(&samples) > 4000, "the samples: {}", peak(&samples));
    assert!(p.stop());
    p.run(4, 40);
    assert!(p.play(1));
    let (start, _) = p.run(200, 40);
    assert!(peak(&start) < 100, "the next start: {}", peak(&start));
}
