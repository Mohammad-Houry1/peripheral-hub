//! The motherboard's lighting chip.
use super::*;
use crate::boards::*;
use hardware::{BoardChip, Id};

/// ASUS chips that drive the whole board, and older ones for the addressable headers only.
const AURA: [u16; 5] = [0x18f3, 0x1939, 0x19af, 0x1aa6, 0x1bed];
const AURA_HEADERS: [u16; 4] = [0x1867, 0x1872, 0x18a3, 0x18a5];
/// LEDs lit on each addressable ASUS header. The chip takes more, but few strips are longer.
const HEADER_LEDS: usize = 120;

/// This PC's lighting chip, if its board is supported.
pub fn board_chip(api: &HidApi) -> Option<(&'static hardware::Board, &DeviceInfo)> {
    let find = |b: &hardware::Board| {
        api.device_list().find(|d| {
            let usage = (d.usage_page(), d.usage());
            let long = || caps(d).is_some_and(|c| c.OutputReportByteLength == 65);
            match b.chip {
                BoardChip::Fusion2 => {
                    b.usb.is_some_and(|id| id.is(d))
                        && usage == (0xff89, 0xcc)
                        && caps(d).is_some_and(|c| c.FeatureReportByteLength == 64)
                }
                BoardChip::Mystic761 => {
                    Id(0x0db0, 0x0076).is(d) && matches!(usage, (1, 0) | (0xff00, 1))
                }
                BoardChip::Mystic162 | BoardChip::Mystic185 => {
                    let own = Id(0x1462, msi_code(&b.name)).is(d);
                    (own || Id(0x0db0, 0x0076).is(d)) && usage == (1, 0)
                }
                BoardChip::Aura => {
                    let known = AURA.iter().chain(&AURA_HEADERS);
                    d.vendor_id() == 0x0b05 && known.clone().any(|p| *p == d.product_id()) && long()
                }
                BoardChip::Polychrome => Id(0x26ce, 0x01a2).is(d) && long(),
            }
        })
    };
    hardware::boards().iter().find_map(|b| Some((b, find(b)?)))
}
/// The four digits in "MAG B550 TOMAHAWK (MS-7C91)", which are also the USB ID.
fn msi_code(name: &str) -> u16 {
    let code = name.split_once("(MS-").and_then(|(_, c)| c.get(..4));
    code.and_then(|c| u16::from_str_radix(c, 16).ok())
        .unwrap_or_default()
}
/// A motherboard's lighting chip, open for writing.
pub struct Board {
    dev: HidDevice,
    chip: BoardChip,
    /// Index in the chip and number of LEDs of each zone.
    zones: Vec<(u8, u8)>,
    pub names: Vec<String>,
    /// What the chip said about itself: the settings of an MSI board, the channels of an ASUS one,
    /// which zones of an ASRock one take red first, whether a Gigabyte chip is the new one.
    said: Vec<u8>,
    /// Colors last sent, and when all of them were last sent together.
    shown: Option<(Vec<[u8; 3]>, Instant)>,
}
impl Board {
    /// None on a board that isn't known: its zones would be someone else's.
    pub fn open(api: &HidApi) -> Option<Self> {
        let (board, info) = board_chip(api)?;
        let mut b = Self {
            dev: info.open_device(api).ok()?,
            chip: board.chip,
            zones: board.zones.iter().map(|z| (z.1, 1)).collect(),
            names: board.zones.iter().map(|z| z.0.clone()).collect(),
            said: vec![],
            shown: None,
        };
        match b.chip {
            BoardChip::Fusion2 => {
                // Only write to a chip that says what it is.
                b.feature(&board_command(&[0x60]))?;
                let mut r = [0u8; 64];
                r[0] = 0xcc;
                b.dev.get_feature_report(&mut r).ok()?;
                let new = info.product_id() == 0x5711;
                let name: &[u8] = if new { b"IT5711-GIGABYTE" } else { b"IT" };
                b.said = vec![new as u8];
                r[12..].starts_with(name).then_some(b)
            }
            BoardChip::Mystic162 | BoardChip::Mystic185 => {
                let code = msi_code(&board.name);
                // The shared USB ID says which board it is in its serial number.
                let serial = info.serial_number().unwrap_or_default();
                if info.vendor_id() == 0x0db0
                    && !serial.to_uppercase().starts_with(&format!("{code:04X}"))
                {
                    return None;
                }
                if code == 0x7c56 {
                    // This board's first firmware uses other settings.
                    let mut ask = [0xcc; 64];
                    ask[..2].copy_from_slice(&[1, 0xb0]);
                    (b.ask(&ask, 0, 0)?[2] >= 6).then_some(())?;
                }
                let len = if b.chip == BoardChip::Mystic162 {
                    162
                } else {
                    185
                };
                let mut r = [0u8; 256];
                r[0] = 0x52;
                let n = b.dev.get_feature_report(&mut r).ok()?;
                // Another length means other settings, and those have broken boards before.
                (n == len || n == len + 1).then_some(())?;
                b.said = r[..len].to_vec();
                Some(b)
            }
            BoardChip::Mystic761 => {
                for (at, leds) in &mut b.zones {
                    *leds = match at {
                        9 => 1,
                        4 => board.pipes[0].max(1),
                        6 => board.pipes[1].max(1),
                        _ => 240,
                    };
                }
                Some(b)
            }
            BoardChip::Aura => {
                let version = b.ask(&aura(&[0x82]), 1, 0x02)?;
                let config = b.ask(&aura(&[0xb0]), 1, 0x30)?;
                let mut table: [u8; 60] = config[4..64].try_into().ok()?;
                let mut said = vec![];
                if AURA_HEADERS.contains(&info.product_id()) {
                    table[0x1b] = 0;
                } else {
                    for ch in 0..16 {
                        b.write(&aura(&[0x31, ch]))?;
                        match b.ask(&aura(&[0xb1]), 1, 0x31) {
                            Some(r) if r[2] == ch && r[3] != 0 => said.push((ch, r[3])),
                            _ => break,
                        }
                    }
                }
                for (zone, channel) in aura_channels(&table, &version[2..18], &said) {
                    b.said.push(channel);
                    let (direct, leds, name) = match zone {
                        0 => (4, table[0x1b], "Board lights and RGB strip headers".into()),
                        h => (h - 1, HEADER_LEDS as u8, format!("Addressable header {h}")),
                    };
                    b.zones.push((direct, leds));
                    b.names.push(name);
                }
                // The older chips take another command for the same thing.
                b.said
                    .insert(0, AURA_HEADERS.contains(&info.product_id()) as u8);
                (!b.zones.is_empty()).then_some(b)
            }
            BoardChip::Polychrome => {
                let read = |what| b.ask(&polychrome_read(what), 0, 0);
                let (counts, swap, used) = (read(2)?, read(3)?, read(1)?);
                b.said = vec![swap[4]];
                const NAMES: [&str; 8] = [
                    "RGB strip header 1",
                    "RGB strip header 2",
                    "Addressable header 1",
                    "Addressable header 2",
                    "Chipset",
                    "I/O cover",
                    "Board edge",
                    "Addressable header 3 or audio",
                ];
                for z in polychrome_zones(&counts[4..12].try_into().ok()?, used[4]) {
                    b.zones.push((z, 1));
                    b.names.push(NAMES[z as usize].into());
                }
                (!b.zones.is_empty()).then_some(b)
            }
        }
    }
    fn write(&self, p: &[u8]) -> Option<()> {
        self.dev.write(p).ok().map(|_| ())
    }
    fn feature(&self, p: &[u8]) -> Option<()> {
        self.dev.send_feature_report(p).ok()
    }
    /// Sends a question and waits for the reply with this byte in this place.
    fn ask(&self, p: &[u8], at: usize, is: u8) -> Option<[u8; 65]> {
        self.write(p)?;
        for _ in 0..4 {
            let mut r = [0u8; 65];
            if self.dev.read_timeout(&mut r, 100).ok()? == 0 {
                return None;
            }
            if is == 0 || r[at] == is {
                return Some(r);
            }
        }
        None
    }
    /// Hands the lights to the app. Nothing here is saved to the board.
    fn setup(&mut self) -> Option<()> {
        match self.chip {
            BoardChip::Fusion2 => {
                for p in board_setup(self.said[0] == 1) {
                    self.feature(&p)?;
                }
            }
            BoardChip::Mystic761 => {
                let command = |bytes: &[(usize, u8)]| {
                    let mut p = [0u8; 64];
                    p[0] = 1;
                    bytes.iter().for_each(|(i, b)| p[*i] = *b);
                    p
                };
                // The board's own light switch may be off.
                if self
                    .ask(&command(&[(1, 0xba)]), 1, 0x5a)
                    .is_some_and(|r| r[6] == 0)
                {
                    self.ask(&command(&[(1, 0xbb), (6, 1)]), 0, 0);
                }
                for port in 0..4 {
                    self.ask(&command(&[(1, 0x84), (6, port)]), 0, 0);
                }
                thread::sleep(Duration::from_millis(20));
                let zones: Vec<u8> = self.zones.iter().map(|z| z.0).collect();
                self.feature(&mystic761_setup(&zones))?;
            }
            BoardChip::Aura => {
                let headers_only = self.said[0] == 1;
                if !headers_only {
                    self.write(&aura(&[0x52, 0x53, 0, 1]))?;
                    let _ = self.dev.read_timeout(&mut [0; 65], 100);
                }
                for &channel in &self.said[1..] {
                    self.write(&if headers_only {
                        aura(&[0x3b, channel, 0, 0xff])
                    } else {
                        aura(&[0x35, channel, 0, 0, 0xff])
                    })?;
                }
            }
            BoardChip::Mystic162 | BoardChip::Mystic185 | BoardChip::Polychrome => {}
        }
        thread::sleep(Duration::from_millis(50));
        Some(())
    }
    fn paint(&mut self, changed: &[(usize, [u8; 3])]) -> Option<()> {
        if matches!(self.chip, BoardChip::Mystic162 | BoardChip::Mystic185) {
            let shared = if self.said.len() == 185 { 74 } else { 41 };
            let own = self.zones.iter().any(|z| z.0 == shared);
            let zones: Vec<_> = changed
                .iter()
                .map(|(i, c)| (self.zones[*i].0, *c))
                .collect();
            mystic_paint(&mut self.said, &zones, own);
            return self.feature(&self.said);
        }
        for &(i, color) in changed {
            let (at, leds) = self.zones[i];
            match self.chip {
                BoardChip::Fusion2 => self.feature(&board_zone(at, color))?,
                BoardChip::Mystic761 => self.feature(&mystic761_zone(at, leds, color))?,
                BoardChip::Aura => {
                    for p in aura_direct(at, &vec![color; leds as usize]) {
                        self.write(&p)?;
                    }
                }
                _ => {
                    let red_first = self.said[0] >> at & 1 == 1;
                    self.ask(&polychrome_zone(at, color, red_first), 0, 0);
                }
            }
        }
        if self.chip == BoardChip::Fusion2 {
            self.feature(&board_commit(self.said[0] == 1))?;
        }
        Some(())
    }
    /// Sends the zones that changed, and all of them every 5 seconds in case another app or
    /// the chip itself replaced them.
    pub fn show(&mut self, colors: Vec<[u8; 3]>) -> bool {
        // First use, or the PC slept and the chip may have reset.
        if self
            .shown
            .as_ref()
            .is_none_or(|(_, at)| at.elapsed() > Duration::from_secs(20))
        {
            self.shown = None;
            if self.setup().is_none() {
                return false;
            }
        }
        let last = self
            .shown
            .take()
            .filter(|(_, at)| at.elapsed() < Duration::from_secs(5));
        let old = last.as_ref().map(|(old, _)| old);
        let changed: Vec<_> = (colors.iter().copied().enumerate().take(self.zones.len()))
            .filter(|(i, color)| old.is_none_or(|old| old.get(*i) != Some(color)))
            .collect();
        self.shown = Some((colors, last.map_or_else(Instant::now, |(_, at)| at)));
        changed.is_empty() || self.paint(&changed).is_some()
    }
}
