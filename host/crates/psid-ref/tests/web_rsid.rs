// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use psid_ref::header;
use sidou_tests::psid_fixtures::{image, rsid_of, Psid, CLOCK_PAL};

const TUNE: &str = "assets/starter/sidou-loop.sid";
const LATE_LINE: u32 = 300;
const FRAME_LATCH: u32 = sidou_sys::PSID_FRAME_PAL - 1;
const SAMPLE_LATCH: u32 = 130;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn vector(at: u16, label: &str) -> String {
    format!(
        "lda #{label} % 256\nsta ${at:04x}\nlda #{label} / 256\nsta ${:04x}\n",
        at + 1
    )
}

fn timer(cia: &str, latch: u32) -> String {
    format!(
        "lda #${:02x}\nsta ${cia}04\nlda #${:02x}\nsta ${cia}05\nlda #$81\nsta ${cia}0d\nlda #$11\nsta ${cia}0e\n",
        latch & 0xFF,
        latch >> 8
    )
}

fn raster(line: u32) -> String {
    format!(
        "lda #${:02x}\nsta $d011\nlda #${:02x}\nsta $d012\nlda #1\nsta $d01a\n",
        0x1B | (line >> 1 & 0x80),
        line & 0xFF
    )
}

const QUIET: &str = "sei\nlda #$7f\nsta $dc0d\nlda $dc0d\n";
const KERNAL_OFF: &str = "lda #$35\nsta <$01\n";
const SAVE: &str = "pha\ntxa\npha\ntya\npha\n";
const RESTORE: &str = "pla\ntay\npla\ntax\npla\nrti\n";

fn drivers(init: u16, play: u16) -> [(&'static str, String); 5] {
    let first = format!("jsr ${init:04x}\n{QUIET}");
    let play = format!("jsr ${play:04x}\n");
    let kernal_raster = |line| format!("{}{}", vector(0x0314, "handler"), raster(line));
    [
        (
            "a raster interrupt late in the frame",
            format!(
                "{first}{}cli\nrts\nhandler:\n{play}asl $d019\njmp $ea31\n",
                kernal_raster(LATE_LINE)
            ),
        ),
        (
            "a CIA timer",
            format!(
                "{first}{}{}cli\nrts\nhandler:\n{play}jmp $ea31\n",
                vector(0x0314, "handler"),
                timer("dc", FRAME_LATCH)
            ),
        ),
        (
            "the hardware vectors, the KERNAL off",
            format!(
                "{first}{KERNAL_OFF}{}{}cli\nforever:\njmp forever\nhandler:\n{SAVE}{play}lda #1\nsta $d019\n{RESTORE}",
                vector(0xFFFE, "handler"),
                raster(0x40)
            ),
        ),
        (
            "a loop that polls the raster",
            format!(
                "{first}wait:\nlda $d012\ncmp #$60\nbne wait\n{play}leave:\nlda $d012\ncmp #$60\nbeq leave\njmp wait\n"
            ),
        ),
        (
            "samples from an NMI over a raster interrupt",
            format!(
                "{first}{KERNAL_OFF}{}{}{}{}cli\nrts\nhandler:\n{SAVE}{play}asl $d019\n{RESTORE}\
                 sample:\npha\ninc <$fb\nlda <$fb\nand #$0f\nsta $d418\nlda $dd0d\npla\nrti\n",
                vector(0xFFFE, "handler"),
                vector(0xFFFA, "sample"),
                raster(0x40),
                timer("dd", SAMPLE_LATCH)
            ),
        ),
    ]
}

fn twin(file: &[u8], driver: impl Fn(u16, u16) -> String) -> Vec<u8> {
    let h = header(file).unwrap();
    let music = &file[h.data_off as usize..][..h.data_len as usize];
    let at = h.load + music.len() as u16;
    let (_, code) = image(&[(at, &driver(h.init, h.play))]);
    let mut p = Psid::new(&[(at, "rts\n")]).flags(CLOCK_PAL | 1 << 4);
    p.load = h.load;
    p.data = [music, &code].concat();
    rsid_of(&p, at)
}

#[test]
fn the_sites_rsid_twins_of_a_psid_tune_are_current() {
    let file = std::fs::read(root().join(TUNE)).unwrap();
    let count = drivers(0, 0).len();
    let tunes: Vec<String> = (0..count)
        .map(|k| {
            let bytes = twin(&file, |init, play| drivers(init, play)[k].1.clone());
            let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            format!(
                "    {{ \"name\": \"{}\", \"rsid\": \"{hex}\" }}",
                drivers(0, 0)[k].0
            )
        })
        .collect();
    let json = format!(
        "{{\n  \"psid\": \"{TUNE}\",\n  \"twins\": [\n{}\n  ]\n}}\n",
        tunes.join(",\n")
    );
    let path = root().join("web/rsid-fixtures.json");
    if std::env::var_os("SIDOU_WEB_TUNE_FIXTURE_UPDATE").is_some() {
        std::fs::write(&path, &json).unwrap();
    }
    assert!(
        std::fs::read_to_string(&path).unwrap_or_default() == json,
        "web/rsid-fixtures.json is not what this build makes: rerun with SIDOU_WEB_TUNE_FIXTURE_UPDATE=1"
    );
}
