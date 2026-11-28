// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::{Mutex, MutexGuard};

use sidou_pack::harness::{
    ldr_h_session, ldr_h_writes, ota_h_boot_cleanup, ota_h_service, ota_h_session, OtaHost,
};
use sidou_pack::{
    crc16, default_cache, enc, loader_identity, loader_release, logical_image, sha256_hex, ufw,
    ufw_file, wrap_loader, Inputs, CHIP_KEY, HEAD_SIZE, LOADER_ID, LOADER_RELEASE, LOADER_SHA256,
    LOADER_STAGE_MAX,
};

const FLASH: usize = 1 << 20;
const OTA_AREA: usize = 0xE0000;
const OTA_RES: usize = 0xE4F00;
const PRODUCT: &str = "FM-1_900";

static HARNESS: Mutex<()> = Mutex::new(());

fn exclusive() -> MutexGuard<'static, ()> {
    HARNESS.lock().unwrap_or_else(|e| e.into_inner())
}

fn pack7(data: &[u8]) -> Vec<u8> {
    let (mut out, mut acc, mut nb) = (Vec::new(), 0u32, 0);
    for &b in data {
        acc |= u32::from(b) << nb;
        nb += 8;
        while nb >= 7 {
            out.push((acc & 0x7F) as u8);
            acc >>= 7;
            nb -= 7;
        }
    }
    if nb > 0 {
        out.push((acc & 0x7F) as u8);
    }
    out
}

fn unpack7(s: &[u8]) -> Vec<u8> {
    let (mut out, mut acc, mut nb) = (Vec::new(), 0u32, 0);
    for &b in s {
        acc |= u32::from(b & 0x7F) << nb;
        nb += 7;
        while nb >= 8 {
            out.push(acc as u8);
            acc >>= 8;
            nb -= 8;
        }
    }
    out
}

struct Installer {
    image: Vec<u8>,
    queue: VecDeque<Vec<u8>>,
    current: Vec<u8>,
    reads: Vec<(u32, u32)>,
    identity: Option<String>,
}

impl Installer {
    fn new(package: &[u8]) -> Box<Self> {
        Box::new(Installer {
            image: logical_image(package),
            queue: VecDeque::new(),
            current: Vec::new(),
            reads: Vec::new(),
            identity: None,
        })
    }

    fn respond(&mut self, addr: u32, data: &[u8]) {
        let n = data.len();
        let mut body = vec![0x00, 0x59, 0x30, (n + 8) as u8, ((n + 8) >> 8) as u8, 0, 0];
        body.extend_from_slice(&addr.to_le_bytes());
        body.extend_from_slice(&[n as u8, (n >> 8) as u8, 0]);
        body.extend_from_slice(data);
        let sum: u32 = body[6..].iter().map(|&b| u32::from(b)).sum();
        body.push(!(sum as u8));
        self.queue.push_back(pack7(&body));
    }

    fn receive(&mut self, msg: &[u8]) {
        assert!(msg.first() == Some(&0xF0) && msg.last() == Some(&0xF7));
        let d = unpack7(&msg[1..msg.len() - 1]);
        assert_eq!(&d[..2], &[0x00, 0x59]);
        match d[2] {
            0x11 => {
                let text: Vec<u8> = d[6..33].iter().copied().take_while(|&b| b != 0).collect();
                self.identity = Some(String::from_utf8(text).unwrap());
            }
            0x30 => {
                let addr = u32::from_le_bytes(d[7..11].try_into().unwrap());
                let len = u32::from_le_bytes([d[11], d[12], d[13], 0]);
                self.reads.push((addr, len));
                if addr == 0xE000_0000 || addr == 0xF000_0000 {
                    self.respond(addr, b"success\0");
                } else {
                    let (a, n) = (addr as usize, len as usize);
                    let data = self.image[a..a + n].to_vec();
                    self.respond(addr, &data);
                }
            }
            c => panic!("unexpected command {c:#x}"),
        }
    }
}

unsafe extern "C" fn send(ctx: *mut c_void, p: *const u8, n: u32) -> i32 {
    let inst = unsafe { &mut *ctx.cast::<Installer>() };
    inst.receive(unsafe { std::slice::from_raw_parts(p, n as usize) });
    0
}

unsafe extern "C" fn frame(ctx: *mut c_void, p: *mut *const u8, n: *mut u32) -> i32 {
    let inst = unsafe { &mut *ctx.cast::<Installer>() };
    let Some(f) = inst.queue.pop_front() else {
        return 0;
    };
    inst.current = f;
    unsafe {
        *p = inst.current.as_ptr();
        *n = inst.current.len() as u32;
    }
    1
}

unsafe extern "C" fn frame_done(_ctx: *mut c_void) {}

struct Device {
    flash: Vec<u8>,
    host: Box<OtaHost>,
}

impl Device {
    fn new(head: &[u8], installer: &mut Installer) -> Self {
        let mut flash = vec![0xFFu8; FLASH];
        flash[..head.len()].copy_from_slice(head);
        let mut d = Device {
            flash,
            host: Box::new(OtaHost {
                ctx: (installer as *mut Installer).cast(),
                send,
                frame,
                frame_done,
                flash: std::ptr::null_mut(),
                flash_len: FLASH as u32,
                now: 0,
                committed: 0,
                parm: [0; 112],
                shown_step: 0,
                shown_code: 0,
            }),
        };
        d.host.flash = d.flash.as_mut_ptr();
        d
    }

    fn session(&mut self) -> i32 {
        unsafe { ota_h_session(&mut *self.host) }
    }

    fn loader_session(&mut self) -> (i32, u32) {
        let rc = unsafe { ldr_h_session(&mut *self.host) };
        (rc, unsafe { ldr_h_writes() })
    }
}

fn jlfs(dcrc: u16, off: u32, size: u32, flags: u8, resvd: u8, index: u16, name: &[u8]) -> [u8; 32] {
    let mut e = [0xFFu8; 32];
    e[2..4].copy_from_slice(&dcrc.to_le_bytes());
    e[4..8].copy_from_slice(&off.to_le_bytes());
    e[8..12].copy_from_slice(&size.to_le_bytes());
    e[12] = flags;
    e[13] = resvd;
    e[14..16].copy_from_slice(&index.to_le_bytes());
    e[16..16 + name.len()].copy_from_slice(name);
    e[16 + name.len()] = 0;
    let c = crc16(&e[2..], 0);
    e[..2].copy_from_slice(&c.to_le_bytes());
    e
}

fn synthetic_head() -> Vec<u8> {
    let mut blob = [0x10u8; 32];
    for i in 0..16 {
        blob[16 + i] = blob[15 - i] ^ if CHIP_KEY >> i & 1 != 0 { 0x00 } else { 0xFF };
    }
    let mut head = vec![0xFFu8; 0x4000];
    head[0x100..0x120].copy_from_slice(&blob);
    head[0x120..0x122].copy_from_slice(&crc16(&blob, 0).to_le_bytes());
    let mut top = vec![0u8; 32];
    top.extend_from_slice(&jlfs(
        crc16(&blob, 0),
        0x100,
        34,
        0x02,
        0x80,
        0,
        b"isd_config.ini",
    ));
    top.extend_from_slice(&jlfs(
        0xFFFF, 0xFF000, 0x1000, 0x12, 0x01, 0xFFFF, b"key_mac",
    ));
    for o in (0..top.len()).step_by(32) {
        enc(&mut top[o..o + 32], 0xFFFF);
    }
    head[..top.len()].copy_from_slice(&top);
    head
}

fn inputs() -> Inputs {
    Inputs {
        uboot: vec![0x33; 14536],
        cfg_tool: vec![0x11; 383],
        eq_cfg_hw: vec![0x22; 655],
    }
}

fn app() -> Vec<u8> {
    let mut a = b"SIDOU test app ".to_vec();
    a.extend_from_slice(b"FM-1_900\0");
    a.extend((0..5000u32).map(|i| (i * 13) as u8));
    a
}

fn loader() -> Vec<u8> {
    let mut l = b"\x04\x88FELUCCA-LOADER-1".to_vec();
    l.extend((0..6000u32).map(|i| (i * 31 % 253) as u8));
    l
}

struct Stock {
    name: &'static str,
    file: &'static str,
    sha256: &'static str,
}

const STOCK: [Stock; 2] = [
    Stock {
        name: "V15",
        file: "stock/FM-1.fwsc",
        sha256: "db1642b2b6fa5c2cccb11ffd13878068bb28601678d3644049f99dc40e7edb8a",
    },
    Stock {
        name: "V16",
        file: "stock/V16-FM-1.fwsc",
        sha256: "d017fb65e70aca97ee29d944470c3515a74581df5c0576bf70de917c7b2b61d5",
    },
];

fn stock_packages() -> Vec<(&'static str, Vec<u8>)> {
    STOCK
        .iter()
        .filter_map(|s| {
            let path = default_cache().join(s.file);
            match std::fs::read(&path) {
                Ok(d) if sha256_hex(&d) == s.sha256 => Some((s.name, d)),
                _ => {
                    println!(
                        "skipping: no {} package at {} (M-VAVE's stock image; not redistributable, so CI has none)",
                        s.name,
                        path.display()
                    );
                    None
                }
            }
        })
        .collect()
}

fn device_head(stock: &[u8]) -> Vec<u8> {
    ufw_file(stock, 0).unwrap().1[..HEAD_SIZE].to_vec()
}

fn package() -> Vec<u8> {
    sidou_pack::package(&inputs(), &app(), &loader(), PRODUCT).unwrap()
}

#[test]
fn the_identity_request_is_answered() {
    let _one = exclusive();
    let pkg = package();
    let mut inst = Installer::new(&pkg);
    inst.queue
        .push_back(vec![0x00, 0x32, 0x45, 0x00, 0x00, 0x00, 0x40, 0x7F]);
    let mut dev = Device::new(&synthetic_head(), &mut inst);
    unsafe { ota_h_service(&mut *dev.host) };
    assert_eq!(inst.identity.as_deref(), Some(PRODUCT));
}

#[test]
fn a_package_stages_its_loader_and_commits() {
    let _one = exclusive();
    let pkg = package();
    let mut inst = Installer::new(&pkg);
    let mut dev = Device::new(&synthetic_head(), &mut inst);
    let rc = dev.session();
    assert_eq!(
        (rc, dev.host.committed),
        (0, 1),
        "step 1 failed: ota.c code {rc}"
    );
    let (_, ota) = ufw_file(&pkg, 100).unwrap();
    let staged = &dev.flash[OTA_AREA..OTA_AREA + ota.len()];
    assert_eq!(&staged[16..26], b"LOADER.BIN");
    assert_eq!(
        u16::from_le_bytes([staged[0], staged[1]]),
        crc16(&staged[2..32], 0)
    );
    assert_eq!(&staged[32..], &ota[32..]);
    let parm = dev.host.parm;
    assert_eq!(&dev.flash[OTA_RES..OTA_RES + 112], &parm);
    assert_eq!(
        u16::from_le_bytes([parm[0], parm[1]]),
        crc16(&parm[2..80], 0)
    );
    assert_eq!(&parm[8..20], b"ota-FM-1_015");
    assert_eq!(
        u32::from_le_bytes(parm[72..76].try_into().unwrap()),
        OTA_AREA as u32
    );
    assert_eq!(
        inst.reads.last(),
        Some(&(0xE000_0000, 8)),
        "no confirmation asked"
    );
    assert_eq!(&dev.flash[..0x4000], synthetic_head().as_slice());
    assert!(dev.flash[0x4000..OTA_AREA].iter().all(|&b| b == 0xFF));
    assert!(dev.flash[OTA_AREA + 0x5000..].iter().all(|&b| b == 0xFF));
    println!("step 1: {} read requests", inst.reads.len());
    assert_eq!(unsafe { ota_h_boot_cleanup(&mut *dev.host) }, 1);
    assert!(dev.flash[OTA_AREA..OTA_AREA + 0x5000]
        .iter()
        .all(|&b| b == 0xFF));
}

const STAGING: std::ops::Range<usize> = OTA_AREA..OTA_AREA + 0x5000;

fn only_the_staging_area_changed(before: &[u8], after: &[u8]) -> bool {
    before[..STAGING.start] == after[..STAGING.start]
        && before[STAGING.end..] == after[STAGING.end..]
}

#[test]
fn step_one_stages_another_boards_package_without_touching_the_app() {
    let _one = exclusive();
    let inputs = inputs();
    let mut flash = sidou_pack::flash_image(&inputs, &app()).unwrap();
    flash.truncate(0x92000);
    let pkg = ufw(&flash, &wrap_loader(&loader()).unwrap(), PRODUCT).unwrap();
    let mut inst = Installer::new(&pkg);
    let mut dev = Device::new(&synthetic_head(), &mut inst);
    let before = dev.flash.clone();
    assert_eq!(dev.session(), 0);
    assert!(
        only_the_staging_area_changed(&before, &dev.flash),
        "step 1 wrote outside its staging area"
    );
}

#[test]
fn the_loader_refuses_another_boards_package_before_anything_is_erased() {
    let _one = exclusive();
    let inputs = inputs();
    let full = sidou_pack::flash_image(&inputs, &app()).unwrap();
    let ota = wrap_loader(&loader()).unwrap();
    let pkg = ufw(&full, &ota, PRODUCT).unwrap();
    let mut inst = Installer::new(&pkg);
    let mut dev = Device::new(&synthetic_head(), &mut inst);
    let (rc, writes) = dev.loader_session();
    assert_eq!((rc, writes > 0), (0, true), "the control package");
    for len in [full.len() - 0x1000, full.len() + 0x1000] {
        let mut flash = full.clone();
        flash.resize(len, 0xFF);
        let pkg = ufw(&flash, &ota, PRODUCT).unwrap();
        let mut inst = Installer::new(&pkg);
        let mut dev = Device::new(&synthetic_head(), &mut inst);
        let before = dev.flash.clone();
        assert_eq!(dev.loader_session(), (-14, 0), "flash.bin of {len} bytes");
        assert!(dev.flash == before, "flash written");
    }
}

#[test]
fn a_foreign_writer_with_an_unbootable_boot_area_is_refused() {
    let _one = exclusive();
    let mut ota = wrap_loader(&loader()).unwrap();
    let at = ota
        .windows(16)
        .position(|w| w == b"FELUCCA-LOADER-1")
        .unwrap();
    ota[at] = b'G';
    let flash = sidou_pack::flash_image(&inputs(), &app()).unwrap();
    let pkg = ufw(&flash, &ota, PRODUCT).unwrap();
    let mut inst = Installer::new(&pkg);
    let mut dev = Device::new(&synthetic_head(), &mut inst);
    let before = dev.flash.clone();
    assert_eq!(dev.session(), -5);
    assert!(dev.flash == before, "flash written");
}

#[test]
fn a_device_with_a_stock_head_takes_our_package() {
    let _one = exclusive();
    let pkg = package();
    for (name, stock) in stock_packages() {
        let mut inst = Installer::new(&pkg);
        let mut dev = Device::new(&device_head(&stock), &mut inst);
        assert_eq!(dev.session(), 0, "over {name}'s head");
        assert_eq!(
            &dev.flash[..HEAD_SIZE],
            device_head(&stock).as_slice(),
            "{name}'s head was written"
        );
    }
}

#[test]
fn the_way_back_to_stock_stays_open() {
    let _one = exclusive();
    let other = sidou_pack::head(&[0x33; 14536], CHIP_KEY).unwrap();
    for (name, stock) in stock_packages() {
        for (over, head) in [("its own", device_head(&stock)), ("another", other.clone())] {
            let mut inst = Installer::new(&stock);
            let mut dev = Device::new(&head, &mut inst);
            let rc = dev.session();
            println!(
                "{name} from SIDOU over {over} boot area: ota.c code {rc}, {} read requests",
                inst.reads.len()
            );
            assert_eq!(
                (rc, dev.host.committed),
                (0, 1),
                "the return to {name} over {over} boot area was refused"
            );
        }
    }
}

fn built_loader() -> Option<Vec<u8>> {
    let dir = std::env::var_os("SIDOU_FM1_BUILD")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| default_cache().join("fm1"));
    let path = dir.join("platform/fm1/loader/loader.bin");
    let l = std::fs::read(&path).ok();
    if l.is_none() {
        println!("skipping: no {} (build the fm1 preset)", path.display());
    }
    l
}

#[test]
fn the_built_loader_is_staged() {
    let _one = exclusive();
    let Some(l) = built_loader() else {
        return;
    };
    let pkg = sidou_pack::package(&inputs(), &app(), &l, PRODUCT).unwrap();
    let mut inst = Installer::new(&pkg);
    let mut dev = Device::new(&synthetic_head(), &mut inst);
    assert_eq!((dev.session(), dev.host.committed), (0, 1));
}

#[test]
fn the_built_loader_is_the_pinned_one_and_fits_the_stock_staging() {
    let Some(l) = built_loader() else {
        return;
    };
    assert_eq!(
        sha256_hex(&l),
        LOADER_SHA256,
        "loader.bin is not the pinned one: SIDOU's loader units, the vendored core or the flags changed"
    );
    assert_eq!(loader_identity(&l), LOADER_ID);
    assert_eq!(loader_release(&sha256_hex(&l)), Some(LOADER_RELEASE));
    let ota = wrap_loader(&l).unwrap();
    println!(
        "ota.bin {} bytes, {} under the stock staging",
        ota.len(),
        LOADER_STAGE_MAX - ota.len()
    );
}

#[test]
fn a_wrong_size_package_is_staged_and_the_built_loader_refuses_it_before_anything_is_erased() {
    let _one = exclusive();
    let Some(l) = built_loader() else {
        return;
    };
    let full = sidou_pack::flash_image(&inputs(), &app()).unwrap();
    let ota = wrap_loader(&l).unwrap();
    for len in [full.len() - 0x1000, full.len() + 0x1000] {
        let mut flash = full.clone();
        flash.resize(len, 0xFF);
        let pkg = ufw(&flash, &ota, PRODUCT).unwrap();
        let v = sidou_pack::verify(&pkg);
        assert!(
            v.problems.iter().any(|p| p.contains("(-14)")),
            "{:?}",
            v.problems
        );
        let mut inst = Installer::new(&pkg);
        let mut dev = Device::new(&synthetic_head(), &mut inst);
        let before = dev.flash.clone();
        assert_eq!(dev.session(), 0, "step 1, flash.bin of {len} bytes");
        assert!(
            only_the_staging_area_changed(&before, &dev.flash),
            "step 1 wrote outside its staging area"
        );
        let mut inst = Installer::new(&pkg);
        let mut dev = Device::new(&synthetic_head(), &mut inst);
        let before = dev.flash.clone();
        assert_eq!(
            dev.loader_session(),
            (-14, 0),
            "the loader, flash.bin of {len} bytes"
        );
        assert!(dev.flash == before, "the loader wrote the flash");
    }
}
