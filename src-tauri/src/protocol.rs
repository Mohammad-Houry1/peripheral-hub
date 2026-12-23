//! Protocol facts from publicly documented Glorious CORE v1 and Barracuda X HID observations.
//! No firmware, pairing or macro write commands are implemented. Mouse configuration writes are explicitly user-initiated.
pub fn mouse_request() -> [u8; 65] {
    let mut b = [0; 65];
    b[..7].copy_from_slice(&[0, 0, 0, 2, 2, 0, 0x83]);
    b
}
pub fn mouse_reply(b: &[u8]) -> Option<(u8, bool)> {
    if b.len() >= 9 && b[1] == 0xa1 && b[6] == 0x83 && b[7] <= 1 && b[8] <= 100 {
        Some((b[8], b[7] == 1))
    } else {
        None
    }
}
/// Reads and writes one of the Barracuda X's registers. leag/razer-barracuda has the framing.
pub fn barracuda_read(register: u8) -> [u8; 4] {
    [3, register, 0, 0]
}
pub fn razer_frame(seq: u8, group: u8, body: &[u8]) -> [u8; 64] {
    let mut b = [0; 64];
    b[..7].copy_from_slice(&[1, 0x80, (4 + body.len()) as u8, 0x50, 0x41, group, seq]);
    b[7..7 + body.len()].copy_from_slice(body);
    b
}
#[derive(Default)]
pub struct Stream(Vec<u8>);
impl Stream {
    pub fn feed(&mut self, b: &[u8]) -> Vec<Vec<u8>> {
        if b.len() < 3 || b[0] != 1 || b[1] != 0x80 {
            return Vec::new();
        }
        let n = b[2] as usize;
        if n > b.len() - 3 {
            return Vec::new();
        }
        self.0.extend_from_slice(&b[3..3 + n]);
        let mut frames = Vec::new();
        loop {
            let Some(i) = self.0.windows(2).position(|a| a == [0x50, 0x49]) else {
                let keep = self.0.last() == Some(&0x50);
                self.0.clear();
                if keep {
                    self.0.push(0x50)
                }
                break;
            };
            self.0.drain(..i);
            if self.0.len() < 10 {
                break;
            }
            let len = u16::from_le_bytes([self.0[8], self.0[9]]) as usize;
            if len > 240 {
                self.0.drain(..2);
                continue;
            }
            if self.0.len() < 10 + len {
                break;
            }
            frames.push(self.0.drain(..10 + len).collect());
        }
        frames
    }
}
pub fn barracuda_write(register: u8, data: &[u8]) -> Vec<u8> {
    let n = data.len() as u8;
    [&[3 + n, register | 0x80, 0, n], data].concat()
}
/// What a frame says about a register. Kind 1 is an answer, 2 comes on its own.
pub fn field(f: &[u8], register: u8, kind: u8) -> Option<&[u8]> {
    let n = *f.get(12)? as usize;
    (f.len() == 13 + n && f.starts_with(&[0x50, 0x49, 8]) && f[10..12] == [register, kind])
        .then(|| &f[13..])
}
pub fn telemetry(f: &[u8], register: u8, kind: u8) -> Option<u8> {
    field(f, register, kind)
        .filter(|data| data.len() == 1)
        .map(|data| data[0])
}
pub fn link(f: &[u8]) -> Option<bool> {
    let x = if f.len() == 14 && f[2] == 8 && f[10..13] == [0x20, 2, 1] {
        f[13]
    } else if f.len() == 12 && f[2] == 0x0e && f[10] == 0xe3 {
        f[11]
    } else {
        return None;
    };
    match x {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}
/// Every key on the ANSI Alloy Origins Core as (LED value, x, row, Windows virtual-key code).
/// LED values follow OpenRGB's hyperx_core_default_values; x is the key's center in quarter-key
/// units (0-73) on the physical layout; Fn has no key code. Generated from src/devices.js.
pub const HYPERX_KEYS: [(u8, u8, u8, u8); 87] = [
    (0, 2, 0, 0x1B),
    (1, 10, 0, 0x70),
    (2, 14, 0, 0x71),
    (3, 18, 0, 0x72),
    (4, 22, 0, 0x73),
    (5, 28, 0, 0x74),
    (6, 32, 0, 0x75),
    (7, 36, 0, 0x76),
    (48, 40, 0, 0x77),
    (49, 46, 0, 0x78),
    (50, 50, 0, 0x79),
    (51, 54, 0, 0x7A),
    (52, 58, 0, 0x7B),
    (53, 63, 0, 0x2C),
    (54, 67, 0, 0x91),
    (55, 71, 0, 0x13),
    (8, 2, 1, 0xC0),
    (9, 6, 1, 0x31),
    (10, 10, 1, 0x32),
    (11, 14, 1, 0x33),
    (12, 18, 1, 0x34),
    (13, 22, 1, 0x35),
    (14, 26, 1, 0x36),
    (15, 30, 1, 0x37),
    (16, 34, 1, 0x38),
    (56, 38, 1, 0x39),
    (57, 42, 1, 0x30),
    (58, 46, 1, 0xBD),
    (59, 50, 1, 0xBB),
    (60, 56, 1, 0x08),
    (61, 63, 1, 0x2D),
    (62, 67, 1, 0x24),
    (63, 71, 1, 0x21),
    (17, 3, 2, 0x09),
    (18, 8, 2, 0x51),
    (19, 12, 2, 0x57),
    (20, 16, 2, 0x45),
    (21, 20, 2, 0x52),
    (22, 24, 2, 0x54),
    (23, 28, 2, 0x59),
    (24, 32, 2, 0x55),
    (64, 36, 2, 0x49),
    (65, 40, 2, 0x4F),
    (66, 44, 2, 0x50),
    (67, 48, 2, 0xDB),
    (68, 52, 2, 0xDD),
    (69, 57, 2, 0xDC),
    (70, 63, 2, 0x2E),
    (71, 67, 2, 0x23),
    (72, 71, 2, 0x22),
    (25, 4, 3, 0x14),
    (26, 9, 3, 0x41),
    (27, 13, 3, 0x53),
    (28, 17, 3, 0x44),
    (29, 21, 3, 0x46),
    (30, 25, 3, 0x47),
    (31, 29, 3, 0x48),
    (32, 33, 3, 0x4A),
    (73, 37, 3, 0x4B),
    (74, 41, 3, 0x4C),
    (75, 45, 3, 0xBA),
    (76, 49, 3, 0xDE),
    (78, 56, 3, 0x0D),
    (33, 4, 4, 0xA0),
    (35, 11, 4, 0x5A),
    (36, 15, 4, 0x58),
    (37, 19, 4, 0x43),
    (38, 23, 4, 0x56),
    (39, 27, 4, 0x42),
    (40, 31, 4, 0x4E),
    (79, 35, 4, 0x4D),
    (80, 39, 4, 0xBC),
    (81, 43, 4, 0xBE),
    (82, 47, 4, 0xBF),
    (84, 54, 4, 0xA1),
    (85, 67, 4, 0x26),
    (41, 2, 5, 0xA2),
    (42, 8, 5, 0x5B),
    (43, 12, 5, 0xA4),
    (45, 28, 5, 0x20),
    (86, 42, 5, 0xA5),
    (87, 48, 5, 0x00),
    (88, 52, 5, 0x5D),
    (89, 58, 5, 0xA3),
    (90, 63, 5, 0x25),
    (91, 67, 5, 0x28),
    (92, 71, 5, 0x27),
];
// 94 LED slots (indexed by LED value), 6+padding channel blocks and seven short 65-byte output reports.
// Per-key color layout for HP HyperX 03F0:098F, as OpenRGB's SetLEDsDirect; onboard profiles use it too.
/// 94 LEDs packed into the keyboard's 380-byte color layout (G, R, B planes per 12 keys).
fn hyperx_planes(leds: &[[u8; 3]; 94]) -> [u8; 380] {
    let mut data = [0u8; 380];
    for (key, rgb) in leds.iter().enumerate() {
        let offset = (key / 12) * 48 + ((key / 6) % 2) * 8 + key % 6;
        data[offset] = rgb[1];
        data[offset + 16] = rgb[0];
        data[offset + 32] = rgb[2];
    }
    data
}
/// A 65-byte output report: report ID 0, a 4-byte command header, then data.
pub fn hyperx_report(head: [u8; 4], data: &[u8]) -> [u8; 65] {
    let mut b = [0u8; 65];
    b[1..5].copy_from_slice(&head);
    b[5..5 + data.len()].copy_from_slice(data);
    b
}
pub fn hyperx_frames(leds: &[[u8; 3]; 94]) -> Vec<[u8; 65]> {
    let data = hyperx_planes(leds);
    data.chunks(60)
        .enumerate()
        .map(|(i, c)| hyperx_report([0xa2, i as u8, 0, c.len() as u8], c))
        .collect()
}
/// Tag NGENUITY writes into every profile header; kept so NGENUITY still recognizes the profile.
const HYPERX_PROFILE_TAG: [u8; 16] = [
    0xb7, 0x5a, 0xdb, 0x1d, 0x51, 0xea, 0xb6, 0x4b, 0xa2, 0xa3, 0x85, 0x6f, 0x2c, 0x02, 0x7d, 0x66,
];
/// Reads one 60-byte chunk (1-13) of a profile's key table. The reply echoes the header.
pub fn hyperx_table_read(profile: u8, chunk: u8) -> [u8; 65] {
    hyperx_report([0x30, profile, chunk, 0x3c], &[])
}
/// NGENUITY's "Save to Keyboard" for profile 1-3, as seen in a USB capture (2026-12-20):
/// game mode, select profile, key table (written back as read), header, lighting frames
/// between begin/end markers, frame descriptor, select profile again.
/// `game` is [block Alt+Tab, 0, 0, 0, game mode on]; only those two bytes were observed.
pub fn hyperx_save(
    profile: u8,
    frames: &[[[u8; 3]; 94]],
    game: [u8; 5],
    table: &[[u8; 60]; 13],
) -> Option<Vec<[u8; 65]>> {
    let n = frames.len();
    if !(1..=3).contains(&profile) || !(1..=56).contains(&n) {
        return None;
    }
    let p = profile;
    let mut out = vec![
        hyperx_report([0x94, p, 0, 5], &game),
        hyperx_report([0x95, 0, 0, 1], &[p]),
    ];
    for (i, chunk) in table.iter().enumerate() {
        let len = if i == 12 { 0x30 } else { 0x3c };
        out.push(hyperx_report(
            [0xb0, p, i as u8 + 1, len],
            &chunk[..len as usize],
        ));
    }
    out.push(hyperx_report([0x93, p << 4, 0, 0x20], &HYPERX_PROFILE_TAG));
    out.push(hyperx_report([0xa4, p, 0, 2], &[0x55, n as u8]));
    for (f, leds) in frames.iter().enumerate() {
        let data = hyperx_planes(leds);
        for (i, c) in data.chunks(60).enumerate() {
            out.push(hyperx_report(
                [0xa5, p << 4 | i as u8, f as u8 + 1, c.len() as u8],
                c,
            ));
        }
    }
    out.push(hyperx_report([0xa4, p, 0, 2], &[0xaa, n as u8]));
    let mut d = [0u8; 23];
    d[..2].copy_from_slice(&[0x09, 0x18]);
    d[10] = n as u8;
    out.push(hyperx_report([0xa0, p, 0, 0x17], &d));
    out.push(hyperx_report([0x95, 0, 0, 1], &[p]));
    Some(out)
}
/// The keyboard's reply to a report: it echoes the first three command bytes, then
/// 02 EC AC for a write, or the requested data for a table read. 0xA4 markers get no reply.
pub fn hyperx_ack(sent: &[u8; 65], reply: &[u8]) -> bool {
    reply.len() >= 6
        && reply[..3] == sent[1..4]
        && (sent[1] == 0x30 && reply[3] == 0x3c || reply[3..6] == [2, 0xec, 0xac])
}
// Gigabyte's lighting chips, 64-byte feature reports. `new` is the IT5711 (048D:5711), which has
// three more zones. The zones of each board are in support/motherboards.json.
pub fn board_command(bytes: &[u8]) -> [u8; 64] {
    let mut p = [0; 64];
    p[0] = 0xcc;
    p[1..=bytes.len()].copy_from_slice(bytes);
    p
}
/// Shows the colors sent since the last commit.
pub fn board_commit(new: bool) -> [u8; 64] {
    board_command(&[0x28, 0xff, if new { 0x07 } else { 0 }])
}
/// Takes the chip over: Windows Dynamic Lighting off, every zone cleared, music mode off, chip
/// effects on for the addressable headers and up to 256 LEDs on each. Nothing here is saved to
/// the chip's flash; commands 0x33, 0x47 and 0x5E would, so never send those.
pub fn board_setup(new: bool) -> Vec<[u8; 64]> {
    let mut v = vec![board_command(&[0x48, 0])];
    v.extend(
        (0x20..=0x27)
            .chain(0x90..if new { 0x93 } else { 0x90 })
            .map(|zone| board_command(&[zone])),
    );
    v.push(board_commit(new));
    v.extend([[0x31, 0, 0], [0x32, 0, 0]].map(|c| board_command(&c)));
    if new {
        v.push(board_command(&[0x34, 0x22, 0x02]));
    }
    v
}
/// One steady color on a zone. Every LED on a header gets the same color.
pub fn board_zone(led: u8, [r, g, b]: [u8; 3]) -> [u8; 64] {
    let mut p = board_command(&[if led < 8 { 0x20 + led } else { 0x90 + led - 8 }]);
    p[2..6].copy_from_slice(&(1u32 << led).to_le_bytes());
    p[11] = 1; // static
    p[12] = 0xff; // full brightness; the color is already scaled
    p[14..17].copy_from_slice(&[b, g, r]);
    p
}
#[cfg(test)]
mod board_tests {
    use super::*;
    #[test]
    fn zone_reports() {
        let p = board_zone(5, [1, 2, 3]);
        assert_eq!(
            p[..18],
            [0xcc, 0x25, 0x20, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0xff, 0, 3, 2, 1, 0]
        );
        assert_eq!(board_zone(9, [0; 3])[..6], [0xcc, 0x91, 0, 2, 0, 0]);
        // Never the commands that write calibration or the saved state to flash.
        for new in [true, false] {
            assert!(board_setup(new)
                .iter()
                .all(|p| p[0] == 0xcc && ![0x33, 0x47, 0x5e].contains(&p[1])));
        }
        // The older chips have no zones past 7 and commit differently.
        assert!(board_setup(false).iter().all(|p| p[1] < 0x90));
        assert_eq!(board_commit(false)[..4], [0xcc, 0x28, 0xff, 0]);
        assert_eq!(board_commit(true)[..4], [0xcc, 0x28, 0xff, 7]);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mouse_invalid() {
        let mut b = mouse_request();
        b[1] = 0xa1;
        b[6] = 0x83;
        b[8] = 76;
        assert_eq!(mouse_reply(&b), Some((76, false)));
        b[8] = 255;
        assert!(mouse_reply(&b).is_none());
        b[8] = 50;
        b[6] = 0x81;
        assert!(mouse_reply(&b).is_none())
    }
    #[test]
    fn split_frames() {
        let f = [0x50, 0x49, 8, 0, 0, 0, 0, 0, 4, 0, 0x21, 1, 1, 78];
        let mut s = Stream::default();
        let mut a = vec![1, 0x80, 6];
        a.extend_from_slice(&f[..6]);
        assert!(s.feed(&a).is_empty());
        let mut b = vec![1, 0x80, 8];
        b.extend_from_slice(&f[6..]);
        let f = s.feed(&b);
        assert_eq!(telemetry(&f[0], 0x21, 1), Some(78));
        assert_eq!(telemetry(&f[0], 0x21, 2), None);
        // One with several values isn't a single one.
        let bands = [0x50, 0x49, 8, 0, 0, 0, 0, 0, 5, 0, 0x15, 1, 2, 5, 9];
        assert_eq!(field(&bands, 0x15, 1), Some(&[5, 9][..]));
        assert_eq!(telemetry(&bands, 0x15, 1), None);
        assert_eq!(field(&bands[..14], 0x15, 1), None);
        assert_eq!(barracuda_write(0x2c, &[30]), [4, 0xac, 0, 1, 30]);
        assert_eq!(barracuda_write(0x15, &[5, 9]), [5, 0x95, 0, 2, 5, 9]);
    }
    #[test]
    fn sizes() {
        assert_eq!(
            &razer_frame(1, 8, &[3, 0x21, 0, 0])[..11],
            &[1, 128, 8, 80, 65, 8, 1, 3, 33, 0, 0]
        );
        let f = hyperx_frames(&[[10, 20, 30]; 94]);
        assert_eq!(f.len(), 7);
        assert_eq!((&f[0][..6], f[6][4]), (&[0, 0xa2, 0, 0, 60, 20][..], 20));
        let mut seen = std::collections::HashSet::new();
        assert!(HYPERX_KEYS
            .iter()
            .all(|(v, x, r, _)| *v < 94 && *x <= 73 && *r < 6 && seen.insert(*v)));
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum MouseAction {
    Lighting {
        effect: u8,
        colors: Vec<[u8; 3]>,
        rate: u8,
        /// Brightness on the cable; also used on wireless unless `wireless` is set.
        brightness: u8,
        #[serde(default)]
        wireless: Option<u8>,
    },
    /// 1-6 stages, one color each, as Glorious CORE sends them (USB capture, 2026-12-20).
    Dpi {
        stages: Vec<u16>,
        colors: Vec<[u8; 3]>,
        active: u8,
    },
    Polling(u16),
    Debounce(u8),
    /// Idle minutes before the mouse sleeps.
    Sleep(u8),
}
impl MouseAction {
    pub fn same_kind(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
    /// Puts the setting in a list that holds one of each kind.
    pub fn put(self, list: &mut Vec<Self>) {
        list.retain(|a| !a.same_kind(&self));
        list.push(self);
    }
    pub fn reports(&self) -> Option<Vec<[u8; 65]>> {
        let mut b = [0u8; 65];
        b[3] = 2;
        match self {
            // Byte-for-byte OpenRGB SinowealthGMOWController::SetMode (lists 258A:2012 and 258A:2023):
            // a mode report, then wired and wireless brightness reports.
            Self::Lighting {
                effect,
                colors,
                rate,
                brightness,
                wireless,
            } => {
                let colors_needed = match effect {
                    0 | 1 | 2 | 6 | 8 => 0..=0,
                    3 => 2..=7,
                    4 | 5 => 1..=1,
                    7 => 1..=2,
                    _ => return None,
                };
                let air = wireless.unwrap_or(*brightness);
                if !colors_needed.contains(&colors.len())
                    || *rate > 100
                    || *brightness > 100
                    || air > 100
                {
                    return None;
                }
                // Speed byte runs slow -> fast: 0x14 -> 0x01, or 0xC8 -> 0x0A for Rave and Wave.
                let r = *rate as u16;
                let speed = if *effect == 7 || *effect == 8 {
                    200 - r * 190 / 100
                } else {
                    20 - r * 19 / 100
                } as u8;
                b[5] = 2;
                b[7] = 1;
                b[8] = 0xff;
                b[9] = *effect;
                b[4] = if *effect == 3 || *effect == 7 {
                    colors.len() as u8 * 3 + 5
                } else if *effect == 5 {
                    8
                } else {
                    5
                };
                b[11] = if *effect == 0 || *effect == 4 {
                    9
                } else {
                    speed
                };
                if *effect == 2 {
                    b[12] = 0xff
                }
                for (i, c) in colors.iter().enumerate() {
                    let c = if *c == [0, 0, 0] { [1, 0, 0] } else { *c };
                    b[12 + 3 * i..15 + 3 * i].copy_from_slice(&c);
                }
                let level = |pct: u8| (pct as u16 * 255 / 100) as u8;
                let mut wired = [0u8; 65];
                wired[3..9].copy_from_slice(&[2, 2, 2, 2, 1, level(*brightness)]);
                let mut radio = wired;
                radio[7] = 0;
                radio[8] = level(air);
                return Some(vec![b, wired, radio]);
            }
            Self::Dpi {
                stages,
                colors,
                active,
            } => {
                let n = stages.len();
                if !(1..=6).contains(&n)
                    || colors.len() != n
                    || stages.iter().any(|x| !(100..=19000).contains(x))
                    || !(1..=n as u8).contains(active)
                {
                    return None;
                }
                // Stages: length, 01 01, 01, count, then X and Y big-endian per stage.
                b[4] = 2 + 4 * n as u8;
                b[5] = 1;
                b[6] = 1;
                b[7] = 1;
                b[8] = n as u8;
                for (i, d) in stages.iter().enumerate() {
                    let p = 9 + 4 * i;
                    let x = d.to_be_bytes();
                    b[p..p + 2].copy_from_slice(&x);
                    b[p + 2..p + 4].copy_from_slice(&x)
                }
                // Stage colors: length, 02 01, 01, then RGB per stage.
                let mut k = [0u8; 65];
                k[3..8].copy_from_slice(&[2, 1 + 3 * n as u8, 2, 1, 1]);
                for (i, c) in colors.iter().enumerate() {
                    k[8 + 3 * i..11 + 3 * i].copy_from_slice(c);
                }
                let mut a = [0; 65];
                a[3..9].copy_from_slice(&[2, 2, 1, 2, 1, *active]);
                return Some(vec![b, k, a]);
            }
            Self::Polling(hz) => {
                if ![125, 250, 500, 1000].contains(hz) {
                    return None;
                }
                b[4] = 1;
                b[5] = 1;
                b[7] = (1000 / hz) as u8
            }
            Self::Debounce(ms) => {
                if *ms > 32 {
                    return None;
                }
                // CORE sends length 7 with the value in the second data byte.
                b[4] = 7;
                b[6] = 8;
                b[7] = 1;
                b[8] = *ms
            }
            // korkje/mxw config/sleep.rs, which lists 258A:2012 and 258A:2023: big-endian seconds.
            Self::Sleep(min) => {
                if !(1..=60).contains(min) {
                    return None;
                }
                b[4] = 2;
                b[6] = 7;
                b[7..9].copy_from_slice(&(*min as u16 * 60).to_be_bytes());
            }
        }
        Some(vec![b])
    }
}
/// The reports for several settings, in order. None if there are none or any is invalid.
pub fn mouse_reports(actions: &[MouseAction]) -> Option<Vec<[u8; 65]>> {
    let all: Vec<_> = actions
        .iter()
        .map(MouseAction::reports)
        .collect::<Option<_>>()?;
    (!all.is_empty()).then(|| all.concat())
}
#[cfg(test)]
mod mouse_settings_tests {
    use super::*;
    #[test]
    fn reports_match_documented_offsets() {
        assert_eq!(&mouse_request()[..7], &[0, 0, 0, 2, 2, 0, 0x83]);
        let light = |effect, colors: &[[u8; 3]], rate| {
            MouseAction::Lighting {
                effect,
                colors: colors.to_vec(),
                rate,
                brightness: 100,
                wireless: None,
            }
            .reports()
        };
        // Static: length 5, rate byte fixed at 9, colour at 0x0C; then wired and wireless brightness.
        let x = light(4, &[[10, 20, 30]], 50).unwrap();
        assert_eq!(&x[0][3..15], &[2, 5, 2, 0, 1, 255, 4, 0, 9, 10, 20, 30]);
        assert_eq!(&x[1][3..9], &[2, 2, 2, 2, 1, 255]);
        assert_eq!(&x[2][3..9], &[2, 2, 2, 2, 0, 255]);
        // Breathing: length 8, speed at 0x0B; black becomes R=1 as in OpenRGB.
        assert_eq!(
            &light(5, &[[0, 0, 0]], 100).unwrap()[0][4..15],
            &[8, 2, 0, 1, 255, 5, 0, 1, 1, 0, 0]
        );
        // Custom breathing with 3 colours: length 3*3+5; Wave uses the slow 0xC8 speed scale.
        assert_eq!(light(3, &[[1, 1, 1]; 3], 0).unwrap()[0][4], 14);
        assert_eq!(light(8, &[], 0).unwrap()[0][11], 0xc8);
        assert_eq!(light(2, &[], 0).unwrap()[0][11..13], [0x14, 0xff]);
        assert!(light(4, &[], 0).is_none());
        assert!(light(9, &[], 0).is_none());
        // Separate wireless brightness only changes the wireless report.
        let split = MouseAction::Lighting {
            effect: 4,
            colors: vec![[1, 2, 3]],
            rate: 0,
            brightness: 100,
            wireless: Some(20),
        }
        .reports()
        .unwrap();
        assert_eq!((split[1][8], split[2][7], split[2][8]), (255, 0, 51));
        // Byte-for-byte what CORE sent for these stages and colors (USB capture, 2026-12-20).
        let x = MouseAction::Dpi {
            stages: vec![450, 600, 800, 1000, 1100, 3200],
            colors: vec![
                [0xff, 0xa4, 0x0d],
                [0xba, 0x01, 0xff],
                [0x26, 0xb4, 0xff],
                [0xff, 0x26, 0x26],
                [0x2e, 0xf6, 0xca],
                [0x18, 0xb3, 0x0a],
            ],
            active: 1,
        }
        .reports()
        .unwrap();
        let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
        assert_eq!(
            hex(&x[0][1..33]),
            "0000021a0101010601c201c2025802580320032003e803e8044c044c0c800c80"
        );
        assert_eq!(x[0][33], 0);
        assert_eq!(
            hex(&x[1][1..26]),
            "00000213020101ffa40dba01ff26b4ffff26262ef6ca18b30a"
        );
        assert_eq!(hex(&x[2][1..9]), "0000020201020101");
        assert_eq!(
            hex(&MouseAction::Debounce(12).reports().unwrap()[0][1..9]),
            "000002070008010c"
        );
        assert_eq!(
            hex(&MouseAction::Polling(500).reports().unwrap()[0][1..8]),
            "00000201010002"
        );
        assert!(MouseAction::Polling(2000).reports().is_none());
        assert!(MouseAction::Debounce(33).reports().is_none());
        assert_eq!(
            hex(&MouseAction::Sleep(5).reports().unwrap()[0][1..9]),
            "000002020007012c"
        );
        assert!(MouseAction::Sleep(0).reports().is_none());
        assert!(MouseAction::Sleep(61).reports().is_none());
        let bad = |stages: Vec<u16>, active| {
            MouseAction::Dpi {
                colors: vec![[0; 3]; stages.len()],
                stages,
                active,
            }
            .reports()
            .is_none()
        };
        assert!(bad(vec![], 1) && bad(vec![400; 7], 1) && bad(vec![400; 3], 4));
    }
}
#[cfg(test)]
mod mouse_batch_tests {
    use super::*;
    #[test]
    fn several_settings_go_out_together_or_not_at_all() {
        let (poll, debounce) = (MouseAction::Polling(500), MouseAction::Debounce(8));
        let both = mouse_reports(&[poll.clone(), debounce.clone()]).unwrap();
        let one_by_one = [poll.reports().unwrap(), debounce.reports().unwrap()].concat();
        assert_eq!(both, one_by_one);
        assert!(mouse_reports(&[poll, MouseAction::Debounce(33)]).is_none());
        assert!(mouse_reports(&[]).is_none());
    }
}
#[cfg(test)]
mod keyboard_save_tests {
    use super::*;
    #[test]
    fn matches_ngenuity_capture() {
        let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
        // Solid red to profile 1, as NGENUITY saved it (its red came out as F2).
        let r = hyperx_save(1, &[[[0xf2, 0, 0]; 94]], [0; 5], &[[0; 60]; 13]).unwrap();
        assert_eq!(r.len(), 2 + 13 + 2 + 7 + 3);
        assert_eq!(hex(&r[0][1..10]), "940100050000000000");
        assert_eq!(hex(&r[1][1..6]), "9500000101");
        assert_eq!(hex(&r[14][1..5]), "b0010d30");
        assert_eq!(
            hex(&r[15][1..21]),
            "93100020b75adb1d51eab64ba2a3856f2c027d66"
        );
        assert_eq!(hex(&r[16][1..7]), "a40100025501");
        assert_eq!(
            hex(&r[17][1..29]),
            "a510013c00000000000000000000000000000000f2f2f2f2f2f20000"
        );
        assert_eq!(hex(&r[23][1..5]), "a5160114");
        assert_eq!(hex(&r[24][1..7]), "a4010002aa01");
        assert_eq!(hex(&r[25][1..16]), "a00100170918000000000000000001");
        assert_eq!(hex(&r[26][1..6]), "9500000101");
        // Breathing to profile 3 was 56 frames; Alt+Tab blocking with game mode on.
        let r = hyperx_save(3, &vec![[[0; 3]; 94]; 56], [1, 0, 0, 0, 1], &[[0; 60]; 13]).unwrap();
        assert_eq!(hex(&r[0][1..10]), "940300050100000001");
        assert_eq!(hex(&r[16][1..7]), "a40300025538");
        assert_eq!(hex(&r[17 + 392 - 1][1..5]), "a5363814");
        assert!(hyperx_save(4, &[[[0; 3]; 94]], [0; 5], &[[0; 60]; 13]).is_none());
        assert!(hyperx_save(1, &vec![[[0; 3]; 94]; 57], [0; 5], &[[0; 60]; 13]).is_none());
        // Replies seen in the capture.
        assert!(hyperx_ack(&r[0], &[0x94, 3, 0, 2, 0xec, 0xac]));
        assert!(!hyperx_ack(&r[0], &[0x94, 1, 0, 2, 0xec, 0xac]));
        assert!(hyperx_ack(
            &hyperx_table_read(1, 1),
            &[0x30, 1, 1, 0x3c, 0, 0]
        ));
    }
}
