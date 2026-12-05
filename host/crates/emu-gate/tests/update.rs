// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use common::installer::{answer_success, serve, Served, LOADER_FINISH};
use common::panel::OCT_DOWN;
use common::usb_host::UsbHost;
use common::{
    assert_panel_setup, build_dir, mailbox, peak, pitch, Machine, GESTURE_MS, UBOOT_REQUEST,
};
use fm1_core::Bus;
use fm1_soc::usb::UsbEvent;
use sidou_sys::{
    GRID_CYAN, GRID_LIGHT_RED, GRID_WHITE, INSTALL_GUARD_MAX_TRIES, INSTALL_GUARD_TRIES_AT,
    INSTALL_GUARD_TRIES_MAGIC, LDR_SCREEN_BAR_W, LDR_SCREEN_HEADLINE_SCALE, LDR_SCREEN_HEADLINE_Y,
    LDR_SCREEN_TITLE_SCALE, LDR_SCREEN_TITLE_Y,
};
use sidou_tests::loader_screen::{
    assert_line, assert_status, bar_lit, colour, line_reads, percent_shown, PERCENT_MAX,
};

const FLASH: usize = 1 << 20;
const APP: std::ops::Range<usize> = 0x4000..0x93000;
const STORE: std::ops::Range<usize> = 0x97000..0xE0000;
const RECORD_SECTOR: std::ops::Range<usize> = 0xE4000..0xE5000;
const RECORD: usize = 0xE4F00;
const RECORD_LEN: usize = 80;
const RECORD_MARK: [u8; 2] = *b"AT";
const LOADER_PRODUCT: &str = "Felucca Update";
const LOADER_PID: u16 = 0x0002;
const ENUMERATE_MS: u64 = 3_000;
const LOADER_HOST_MS: u64 = 1;
const RESTART_MS: u64 = 2_000;
const PWR_CON: u32 = 0x10000;
const TIMER4_CON: u32 = 0x10800;
const PANEL_ON_MS: u64 = 2_000;
const PANEL_STEP_CYCLES: u64 = 1_000;
const CORE_RESET: u32 = 1 << 4;
const FLASH_OPS_PER_SECTOR: u32 = 1 + 16;
const A4_KEY: u8 = common::panel::KEY0 + 16;
const PLAY_MS: u64 = 900;
const SECTOR: usize = 0x1000;
const RAM_RECORD: u32 = 0x01C7_FD88;
const RAM_RECORD_LEN: usize = 112;
const GUARD_MS: u64 = 50;

struct Update {
    package: Vec<u8>,
    image: Vec<u8>,
    loader: Vec<u8>,
    flash_bin: Vec<u8>,
}

fn update() -> Option<Update> {
    let path = build_dir()?.join("sidou.fwsc");
    let Ok(package) = std::fs::read(&path) else {
        println!(
            "skipping the loader tests: no {} (run sidou-pack first)",
            path.display()
        );
        return None;
    };
    let ota = sidou_pack::ufw_file(&package, 100).expect("ota.bin").1;
    Some(Update {
        image: sidou_pack::logical_image(&package),
        loader: sidou_pack::unwrap_loader(&ota).expect("the package's loader"),
        flash_bin: sidou_pack::ufw_file(&package, 0).expect("flash.bin").1,
        package,
    })
}

fn store_bytes() -> Vec<u8> {
    let mut x = 0x2468_ACE1u32;
    (0..STORE.len())
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x as u8
        })
        .collect()
}

fn after_step_one(u: &Update) -> Vec<u8> {
    let mut flash = vec![0xFFu8; FLASH];
    flash[..u.flash_bin.len()].copy_from_slice(&u.flash_bin);
    for b in &mut flash[APP] {
        *b ^= 0xA5;
    }
    flash[STORE].copy_from_slice(&store_bytes());
    let mut record = [0u8; RECORD_LEN];
    record[6..8].copy_from_slice(&RECORD_MARK);
    record[8..20].copy_from_slice(b"ota-FM-1_900");
    let crc = sidou_pack::crc16(&record[2..], 0);
    record[..2].copy_from_slice(&crc.to_le_bytes());
    flash[RECORD..RECORD + RECORD_LEN].copy_from_slice(&record);
    flash
}

fn has_record(flash: &[u8]) -> bool {
    flash[RECORD + 6..RECORD + 8] == RECORD_MARK
}

fn cut_after_first_sector(u: &Update) -> Vec<u8> {
    let mut flash = after_step_one(u);
    let first = APP.start..APP.start + SECTOR;
    flash[first.clone()].copy_from_slice(&u.flash_bin[first]);
    flash
}

fn installed_with_record(u: &Update) -> Vec<u8> {
    let mut flash = after_step_one(u);
    flash[APP].copy_from_slice(&u.flash_bin[APP]);
    flash
}

fn ram_record(m: &mut Machine) -> Vec<u8> {
    (RAM_RECORD..RAM_RECORD + RAM_RECORD_LEN as u32)
        .map(|a| m.soc.read8(a))
        .collect()
}

fn assert_hands_back_to_the_loader(u: &Update, flash: &[u8]) -> Machine {
    let mut m = Machine::boot_installed(&u.package, flash);
    while m.soc.read32(PWR_CON) & CORE_RESET == 0 {
        assert!(
            m.ms() < GUARD_MS,
            "SIDOU booted over an unfinished install instead of handing back to the loader"
        );
        m.run_cycles(PANEL_STEP_CYCLES);
    }
    assert!(
        !m.soc.lcd.display_on,
        "SIDOU's boot ran before the hand-over"
    );
    let ram = ram_record(&mut m);
    assert_eq!(
        &ram[..RECORD_LEN],
        &flash[RECORD..RECORD + RECORD_LEN],
        "the RAM record is not the flash record"
    );
    assert!(
        ram[RECORD_LEN..].iter().all(|&b| b == 0),
        "the RAM record's tail is not step 1's zeros"
    );
    m
}

fn power_on(flash: &[u8], u: &Update) -> Machine {
    let mut m = Machine::boot_loader(flash, &u.loader);
    m.lcd_commands = Some(Vec::new());
    while m.soc.read32(TIMER4_CON) == 0 {
        assert!(m.ms() < PANEL_ON_MS, "TIMER4 was never started");
        m.run_cycles(PANEL_STEP_CYCLES);
    }
    assert!(
        m.soc.lcd.display_on,
        "TIMER4 runs before the panel is on: the panel's waits must not depend on it"
    );
    m.usb = Some(UsbHost::plug(&mut m.soc));
    m.usb.as_mut().expect("a host").start();
    while !UsbHost::configured(&m.soc) {
        assert!(
            m.ms() < ENUMERATE_MS,
            "the loader did not enumerate: {:?}",
            m.soc.usb.events
        );
        m.usb_frames(1);
    }
    assert!(
        m.soc.usb.events.contains(&UsbEvent::Configured {
            product: LOADER_PRODUCT.into(),
            vid: 0x1209,
            pid: LOADER_PID,
        }),
        "{:?}",
        m.soc.usb.events
    );
    m.usb_frames_jit = true;
    m
}

fn assert_waiting(m: &Machine) {
    let fb = &m.soc.lcd.fb;
    assert!(m.soc.lcd.display_on, "the panel is off");
    let title = colour(GRID_CYAN);
    assert_line(
        fb,
        LDR_SCREEN_TITLE_Y,
        LDR_SCREEN_TITLE_SCALE,
        title,
        "SIDOU",
    );
    assert_status(
        fb,
        colour(GRID_WHITE),
        ["UPDATE MODE", "CONNECT USB", "RUN THE INSTALLER"],
    );
}

#[derive(Default)]
struct Watched {
    bars: Vec<u32>,
    percents: Vec<u32>,
}

impl Watched {
    fn look(&mut self, m: &Machine) {
        let fb = &m.soc.lcd.fb;
        if let Some(lit) = bar_lit(fb).filter(|&b| self.bars.last() != Some(&b)) {
            self.bars.push(lit);
        }
        if let Some(p) = percent_shown(fb).filter(|&p| self.percents.last() != Some(&p)) {
            self.percents.push(p);
        }
    }

    fn assert_forward_to_full(&self) {
        for (name, seen, full) in [
            ("bar", &self.bars, LDR_SCREEN_BAR_W),
            ("percent", &self.percents, PERCENT_MAX),
        ] {
            assert!(
                seen.windows(2).all(|w| w[0] < w[1]),
                "the {name} went back: {seen:?}"
            );
            assert_eq!(seen.last(), Some(&full), "the {name} ended at {seen:?}");
        }
    }
}

fn finish(m: &mut Machine, served: &Served) -> Vec<u8> {
    let flags = served.finish_flags.unwrap_or_else(|| {
        panic!(
            "the loader stopped asking after {} reads",
            served.reads.len()
        )
    });
    m.usb_frames_jit = false;
    answer_success(m, flags, LOADER_FINISH);
    let start = m.ms();
    while m.soc.read32(PWR_CON) & CORE_RESET == 0 {
        assert!(
            m.ms() - start < RESTART_MS,
            "no core reset after the success"
        );
        m.usb_frames(1);
    }
    m.soc.flash.mem.clone()
}

fn assert_installed(u: &Update, before: &[u8], after: &[u8]) {
    assert!(
        after[APP] == u.flash_bin[APP],
        "the app area is not the package's"
    );
    assert!(
        after[..APP.start] == before[..APP.start],
        "the flash head was written"
    );
    assert!(after[STORE] == before[STORE], "the store was written");
    assert!(
        after[RECORD_SECTOR].iter().all(|&b| b == 0xFF),
        "the update record is still there: the boot stage would run the loader again"
    );
}

fn assert_boots_and_plays(u: &Update, flash: &[u8]) {
    assert_boots_and_plays_after_tries(u, flash, 0);
}

fn assert_boots_and_plays_after_tries(u: &Update, flash: &[u8], tries: u32) {
    let mut m = Machine::boot_installed(&u.package, flash);
    if tries > 0 {
        m.soc
            .write32(INSTALL_GUARD_TRIES_AT, INSTALL_GUARD_TRIES_MAGIC | tries);
    }
    m.key(A4_KEY, true);
    m.run_ms(PLAY_MS);
    let left = m.left();
    let tail: Vec<f32> = left[left.len() / 2..]
        .iter()
        .map(|&s| f32::from(s))
        .collect();
    let f0 = pitch(&tail);
    println!(
        "the installed SIDOU plays A4 at {f0:.2} Hz, peak {}",
        peak(&tail)
    );
    assert!(
        peak(&tail) > 2000.0 * common::boot_gain(),
        "the installed SIDOU is silent"
    );
    assert!(
        (f0 / 440.0 - 1.0).abs() < 0.005,
        "the installed SIDOU plays {f0:.2} Hz"
    );
}

#[test]
fn an_install_through_the_loader_shows_its_progress_and_boots_sidou() {
    let Some(u) = update() else { return };
    let before = after_step_one(&u);
    let mut m = power_on(&before, &u);
    let log = m.lcd_commands.take().expect("the panel's commands");
    assert_panel_setup(&m, &log);
    assert_waiting(&m);
    let mut watched = Watched::default();
    let served = serve(&mut m, &u.image, LOADER_FINISH, LOADER_HOST_MS, |m| {
        watched.look(m);
        false
    });
    watched.look(&m);
    println!(
        "{} reads; bar {:?}; percent {:?}",
        served.reads.len(),
        watched.bars,
        watched.percents
    );
    watched.assert_forward_to_full();
    let after = finish(&mut m, &served);
    assert_installed(&u, &before, &after);
    assert_boots_and_plays(&u, &after);
}

#[test]
fn an_install_cut_off_mid_write_waits_in_update_mode_and_the_next_install_finishes_it() {
    let Some(u) = update() else { return };
    let before = after_step_one(&u);
    let mut m = power_on(&before, &u);
    let cut_at = FLASH_OPS_PER_SECTOR * (APP.len() as u32 / 0x1000) / 2;
    m.soc.flash.cut_at = Some(cut_at);
    let served = serve(&mut m, &u.image, LOADER_FINISH, LOADER_HOST_MS, |m| {
        m.soc.flash.cut()
    });
    assert!(
        served.finish_flags.is_none(),
        "the install finished before the cut"
    );
    let percent = percent_shown(&m.soc.lcd.fb).expect("a percent on the screen at the cut");
    println!(
        "the power was cut at {percent}% ({} reads)",
        served.reads.len()
    );
    assert!((1..PERCENT_MAX).contains(&percent), "cut at {percent}%");
    let cut = m.soc.flash.mem.clone();
    assert!(
        has_record(&cut),
        "the record went before the install finished"
    );
    assert!(
        cut[APP] != u.flash_bin[APP],
        "the cut install wrote everything"
    );

    let mut m = power_on(&cut, &u);
    assert_waiting(&m);
    let served = serve(&mut m, &u.image, LOADER_FINISH, LOADER_HOST_MS, |_| false);
    let after = finish(&mut m, &served);
    assert_installed(&u, &before, &after);
    assert_boots_and_plays(&u, &after);
}

#[test]
fn sidou_booted_over_a_cut_off_install_hands_back_to_the_loader_which_finishes_it() {
    let Some(u) = update() else { return };
    let before = cut_after_first_sector(&u);
    let mut m = assert_hands_back_to_the_loader(&u, &before);
    assert_eq!(
        m.soc.read32(INSTALL_GUARD_TRIES_AT),
        INSTALL_GUARD_TRIES_MAGIC | 1,
        "the hand-over was not counted"
    );
    let mut m = power_on(&before, &u);
    assert_waiting(&m);
    let served = serve(&mut m, &u.image, LOADER_FINISH, LOADER_HOST_MS, |_| false);
    let after = finish(&mut m, &served);
    assert_installed(&u, &before, &after);
    assert_boots_and_plays(&u, &after);
}

fn power_on_holding_oct_down(u: &Update, flash: &[u8], release: Option<u64>) -> Machine {
    let mut m = Machine::boot_installed(&u.package, flash);
    m.stop_at_reset = true;
    m.key(OCT_DOWN, true);
    if let Some(at) = release {
        m.run_ms(at);
        m.key(OCT_DOWN, false);
    }
    m
}

#[test]
fn oct_down_held_at_power_on_over_a_cut_off_install_reaches_uboot() {
    let Some(u) = update() else { return };
    let flash = cut_after_first_sector(&u);
    let mut m = power_on_holding_oct_down(&u, &flash, None);
    m.run_ms(GESTURE_MS + 200);
    assert_eq!(
        &mailbox(&mut m)[..15],
        UBOOT_REQUEST,
        "OCT- held over an unfinished install did not reach UBOOT"
    );
    assert!(m.reset_due(), "no reset request");
    assert_eq!(
        m.soc.read32(PWR_CON) & CORE_RESET,
        0,
        "handed over to the loader although OCT- was held"
    );
}

#[test]
fn oct_down_let_go_within_the_second_over_a_cut_off_install_still_hands_back() {
    let Some(u) = update() else { return };
    let flash = cut_after_first_sector(&u);
    let release = GESTURE_MS / 2;
    let mut m = power_on_holding_oct_down(&u, &flash, Some(release));
    m.run_ms(GUARD_MS);
    assert_ne!(
        &mailbox(&mut m)[..15],
        UBOOT_REQUEST,
        "UBOOT although OCT- was let go at {release} ms"
    );
    assert_ne!(
        m.soc.read32(PWR_CON) & CORE_RESET,
        0,
        "no hand-over to the loader after OCT- was let go"
    );
}

#[test]
fn sidou_boots_over_a_record_that_is_not_an_install_s_or_after_the_guard_tried_enough() {
    let Some(u) = update() else { return };
    for (case, byte) in [
        ("a damaged CRC", 0usize),
        ("no mark", 6),
        ("a damaged body", 40),
    ] {
        let mut flash = installed_with_record(&u);
        flash[RECORD + byte] ^= 0x01;
        println!("{case}");
        assert_boots_and_plays(&u, &flash);
    }
    println!("the guard has tried {INSTALL_GUARD_MAX_TRIES} times");
    assert_boots_and_plays_after_tries(&u, &installed_with_record(&u), INSTALL_GUARD_MAX_TRIES);
}

#[test]
fn a_package_the_loader_refuses_shows_update_failed_with_its_code() {
    let Some(u) = update() else { return };
    let before = after_step_one(&u);
    let mut m = power_on(&before, &u);
    let mut image = u.image.clone();
    let flash_bin_at = sidou_pack::ufw_file(&u.package, 0).expect("flash.bin").0;
    image[flash_bin_at + APP.start + 0x100] ^= 0xFF;
    let failed = |m: &mut Machine| {
        let fb = &m.soc.lcd.fb;
        line_reads(
            fb,
            LDR_SCREEN_HEADLINE_Y,
            LDR_SCREEN_HEADLINE_SCALE,
            colour(GRID_LIGHT_RED),
            "UPDATE FAILED",
        )
    };
    let served = serve(&mut m, &image, LOADER_FINISH, LOADER_HOST_MS, failed);
    assert!(
        served.finish_flags.is_none(),
        "the loader finished a damaged package"
    );
    m.usb_frames(LOADER_HOST_MS);
    let alert = colour(GRID_LIGHT_RED);
    assert_status(
        &m.soc.lcd.fb,
        alert,
        ["UPDATE FAILED", "ERROR -12", "RUN THE INSTALLER"],
    );
    assert!(
        m.soc.flash.mem == before,
        "a damaged package wrote the flash"
    );
}
