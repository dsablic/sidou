// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use super::usb_host::UsbHost;
use super::Machine;

pub const UPGRADE: [u8; 6] = [0xF0, 0x22, 0x24, 0x35, 0x7F, 0xF7];
pub const STEP_ONE_FINISH: u32 = 0xE000_0000;
pub const LOADER_FINISH: u32 = 0xF000_0000;
pub const SUCCESS: &[u8; 8] = b"success\0";
const READ_REQUEST: u8 = 0x30;
const READ_REQUEST_LEN: usize = 13;
const READ_MAX: u32 = 512;
const IDLE_MS: u64 = 8_000;
const NAK_MS: u64 = 1_000;

pub fn pack7(b: &[u8]) -> Vec<u8> {
    let (mut acc, mut nb, mut o) = (0u32, 0u32, Vec::new());
    for &x in b {
        acc |= u32::from(x) << nb;
        nb += 8;
        while nb >= 7 {
            o.push((acc & 0x7F) as u8);
            acc >>= 7;
            nb -= 7;
        }
    }
    if nb > 0 {
        o.push((acc & 0x7F) as u8);
    }
    o
}

pub fn unpack7(b: &[u8]) -> Vec<u8> {
    let (mut acc, mut nb, mut o) = (0u32, 0u32, Vec::new());
    for &x in b {
        acc |= u32::from(x & 0x7F) << nb;
        nb += 7;
        if nb >= 8 {
            o.push(acc as u8);
            acc >>= 8;
            nb -= 8;
        }
    }
    o
}

pub fn sysex_packets(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for (i, c) in b.chunks(3).enumerate() {
        let last = (i + 1) * 3 >= b.len();
        out.push(if last { 4 + c.len() as u8 } else { 4 });
        out.extend((0..3).map(|j| c.get(j).copied().unwrap_or(0)));
    }
    out
}

pub fn send(m: &mut Machine, bytes: &[u8]) {
    for msg in UsbHost::messages(bytes) {
        UsbHost::send(&mut m.soc, &msg);
    }
}

pub fn replies(in1: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut sx = Vec::new();
    for p in in1.concat().chunks(4) {
        let n = match p[0] & 15 {
            4 | 7 => 3,
            5 => 1,
            6 => 2,
            _ => 0,
        };
        for &b in &p[1..1 + n] {
            if b == 0xF0 {
                sx.clear();
            }
            sx.push(b);
            if b == 0xF7 && sx.len() > 2 {
                let d = unpack7(&sx[1..sx.len() - 1]);
                if d.len() >= 7 && d[..2] == [0, 0x59] {
                    out.push(d[2..].to_vec());
                }
            }
        }
    }
    out
}

pub fn read_response(flags: u8, addr: u32, data: &[u8]) -> Vec<u8> {
    let n = data.len();
    let mut body = vec![0, 0x59, 0x30, (n + 8) as u8, ((n + 8) >> 8) as u8, 0, flags];
    body.extend_from_slice(&addr.to_le_bytes());
    body.extend_from_slice(&[n as u8, (n >> 8) as u8, 0]);
    body.extend_from_slice(data);
    let sum = body[6..].iter().fold(0u8, |s, &b| s.wrapping_add(b));
    body.push(!sum);
    let mut sx = vec![0xF0];
    sx.extend(pack7(&body));
    sx.push(0xF7);
    sx
}

fn host(m: &mut Machine) -> &mut UsbHost {
    m.usb.as_mut().expect("a host")
}

pub struct Served {
    pub reads: Vec<(u32, u32)>,
    pub finish_flags: Option<u8>,
}

pub fn serve(
    m: &mut Machine,
    image: &[u8],
    finish: u32,
    latency_ms: u64,
    mut stop: impl FnMut(&mut Machine) -> bool,
) -> Served {
    host(m).ep1_in.clear();
    UsbHost::send(&mut m.soc, &UPGRADE);
    let mut reads = Vec::new();
    let (mut taken, mut idle, mut naked) = (0usize, 0u64, 0u64);
    while idle < IDLE_MS && !stop(m) {
        let sent = m.soc.usb.out_packets;
        m.usb_frames(1);
        idle += 1;
        if UsbHost::pending(&m.soc) == 0 || m.soc.usb.out_packets != sent {
            naked = 0;
        } else {
            naked += 1;
            assert!(
                naked <= NAK_MS,
                "the device NAKed the installer for {naked} ms after {} reads ({} packets unsent; \
                 pc {:#x})",
                reads.len(),
                UsbHost::pending(&m.soc),
                m.cpu.pc
            );
        }
        assert!(
            m.resets.is_empty() && !m.reset_due(),
            "the device restarted ({:?}) after {} reads",
            m.resets,
            reads.len()
        );
        let fresh = host(m).ep1_in.len();
        if fresh == taken {
            continue;
        }
        let r = replies(&host(m).ep1_in[taken..fresh]);
        taken = fresh;
        for d in &r {
            if d[0] != READ_REQUEST || d.len() != READ_REQUEST_LEN {
                continue;
            }
            let flags = d[4];
            let addr = u32::from_le_bytes([d[5], d[6], d[7], d[8]]);
            let n = u32::from_le_bytes([d[9], d[10], d[11], 0]);
            idle = 0;
            if addr == finish {
                return Served {
                    reads,
                    finish_flags: Some(flags),
                };
            }
            assert!(
                n <= READ_MAX && (addr + n) as usize <= image.len(),
                "a read outside the package: {addr:#x}+{n}"
            );
            m.usb_frames(latency_ms);
            let answer = read_response(flags, addr, &image[addr as usize..(addr + n) as usize]);
            UsbHost::send(&mut m.soc, &answer);
            reads.push((addr, n));
        }
    }
    Served {
        reads,
        finish_flags: None,
    }
}

pub fn answer_success(m: &mut Machine, flags: u8, finish: u32) {
    send(m, &sysex_packets(&read_response(flags, finish, SUCCESS)));
}
