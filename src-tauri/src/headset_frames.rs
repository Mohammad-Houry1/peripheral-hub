//! How newer headsets wrap their commands. Only the facts are from public research on each model;
//! HARDWARE.md names the sources.
use crate::peripherals::{
    padded,
    Packet::{self, *},
};

/// HyperX's headsets from when it was Kingston's.
pub fn kingston(command: u8, value: u8) -> Packet {
    const HEAD: [u8; 15] = [
        6, 0, 2, 0, 0x9a, 0, 0, 0x68, 0x4a, 0x8e, 0x0a, 0, 0, 0, 0xbb,
    ];
    Write(padded(&[&HEAD[..], &[command, value]].concat(), 62))
}
/// The Cloud Alpha S's control box: 9 asks for its state, 7 switches sidetone over.
pub fn alpha_s(command: u8) -> Packet {
    let p = [6, 0, 1, 0, 0x9b, 0, 0, 0x68, 0x4a, 0x8e, command];
    Poll(padded(&p, 62), 6)
}
/// The BlackShark V2 Pro's registers. The byte before the register is 3 to read, and counts the
/// data too when it writes.
pub fn shark_v2(register: u8, data: &[u8]) -> Packet {
    let n = data.len() as u8;
    let head = [
        2,
        0x80,
        8 + n,
        0,
        0,
        0x50,
        0x41,
        8,
        0,
        3 + n,
        register,
        0,
        n,
    ];
    Write(padded(&[&head[..], data].concat(), 64))
}
/// Whether its receiver passes commands on to the headset, and the time that takes.
pub fn shark_v2_remote(on: bool) -> [Packet; 2] {
    let p = [2, 0x80, 7, 0, 0, 0x50, 0x41, 0x0e, 0, 2, 0xe1, on as u8];
    [Tell(padded(&p, 64)), Pause(35)]
}
/// The registers of the BlackShark V3 and V3 Pro, over their receivers.
pub fn shark_v3(register: u8, data: &[u8]) -> Packet {
    let n = data.len() as u8;
    let head = [2, 0, 0x60, 0, 0, 0, 4 + n, 0, 0, 0x80, register, 0, n];
    let mut p = padded(&[&head[..], data].concat(), 64);
    p[62] = check(&p);
    Write(p)
}
/// The check byte of such a report.
pub fn check(p: &[u8]) -> u8 {
    p[..62].iter().fold(0, |a, b| a ^ b)
}
/// A band of the Cloud Alpha S for one ear: a peak that is as wide as the band, in half decibels.
pub fn alpha_s_band(ear: u8, band: u8, hz: u16, half: i16) -> Packet {
    // Numbers with 23 bits after the point.
    let gain = ((half as i32) << 22).to_le_bytes();
    let numbers = [band as i32, 0, hz as i32, 1 << 23].map(i32::to_le_bytes);
    let head = [6, 0, 0x0d, 0, 0x41, 0, 4 + ear, 0x30, 0x2b, 0xae];
    let p = [&head[..], &numbers.concat(), &gain].concat();
    Poll(padded(&p, 62), 6)
}
/// Sony's INZONE headsets: reads a value, or sets it if there's data.
pub fn inzone(event: u8, data: &[u8]) -> Packet {
    let n = data.len() as u8;
    let kind = if n == 0 { 1 } else { 2 };
    // The two bytes after the kind come back in the answer.
    let head = [
        2,
        12 + n,
        1,
        0,
        0xfc,
        8 + n,
        0x96,
        0xc3,
        0x41,
        event,
        kind,
        event,
        1,
    ];
    let mut p = [&head[..], data].concat();
    p.push(p[6..].iter().fold(0, |a: u8, b| a.wrapping_add(*b)));
    Write(padded(&p, 64))
}
/// Audeze's Maxwell headsets.
pub fn maxwell(body: &[u8]) -> Packet {
    let n = body.len() as u8;
    let head = [6, 4 + n, 0x80, 5, 0x5a, n, 0];
    Poll(padded(&[&head[..], body].concat(), 62), 7)
}
/// The Astro A50's base station.
pub fn astro(command: u8, handle: u8, data: &[u8]) -> Packet {
    let head = [2, 0x0c, 3 + data.len() as u8, 0, command, handle];
    Write(padded(&[&head[..], data].concat(), 64))
}
