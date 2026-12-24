// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later

pub const REGISTERS: usize = 25;
pub const CONTROLS: [usize; 3] = [4, 11, 18];
pub const VOLUME: usize = 24;

const SYSEX: u8 = 0xf0;
const SYSEX_END: u8 = 0xf7;
const ELEKTRON_ASID: u8 = 0x2d;
const MASKS: usize = 4;
const IDS_PER_MASK: usize = 7;
const REGISTER_OF_ID: [usize; 28] = [
    0x00, 0x01, 0x02, 0x03, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11,
    0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x04, 0x0b, 0x12, 0x04, 0x0b, 0x12,
];

#[derive(Clone, Debug, PartialEq)]
pub enum Asid {
    Start,
    Stop,
    Registers(Vec<(usize, u8)>),
}

pub fn is_asid(message: &[u8]) -> bool {
    message.starts_with(&[SYSEX, ELEKTRON_ASID])
}

pub fn decode(message: &[u8]) -> Asid {
    let body = message
        .strip_prefix(&[SYSEX, ELEKTRON_ASID])
        .and_then(|m| m.strip_suffix(&[SYSEX_END]))
        .unwrap_or_else(|| panic!("not a whole ASID message: {message:02x?}"));
    assert!(body.iter().all(|b| b & 0x80 == 0), "{message:02x?}");
    match body {
        [0x4c] => Asid::Start,
        [0x4d] => Asid::Stop,
        [0x4e, rest @ ..] => Asid::Registers(registers(rest)),
        _ => panic!("an unknown ASID message: {message:02x?}"),
    }
}

fn registers(body: &[u8]) -> Vec<(usize, u8)> {
    let (masks, rest) = body.split_at(MASKS);
    let (msbs, data) = rest.split_at(MASKS);
    let bit = |of: &[u8], id: usize| of[id / IDS_PER_MASK] >> (id % IDS_PER_MASK) & 1;
    let present: Vec<usize> = (0..REGISTER_OF_ID.len())
        .filter(|&id| bit(masks, id) == 1)
        .collect();
    assert_eq!(present.len(), data.len(), "a byte a register: {body:02x?}");
    present
        .iter()
        .zip(data)
        .map(|(&id, low)| (REGISTER_OF_ID[id], low | bit(msbs, id) << 7))
        .collect()
}

#[derive(Default)]
pub struct Receiver {
    pub registers: [Option<u8>; REGISTERS],
    pub heard: Vec<Asid>,
}

impl Receiver {
    pub fn take(&mut self, message: &[u8]) -> Asid {
        let m = decode(message);
        if let Asid::Registers(writes) = &m {
            for &(register, value) in writes {
                self.registers[register] = Some(value);
            }
        }
        self.heard.push(m.clone());
        m
    }

    pub fn holds(&self, chip: &[u8; REGISTERS]) -> bool {
        self.registers.iter().zip(chip).all(|(r, c)| *r == Some(*c))
    }
}
