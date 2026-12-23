//! Logitech devices, by HID++ 2.0: each one says what it is and which lights it has, so there is no
//! list to keep. Colors are only shown, never saved on the device.
use super::*;
use crate::{
    audio::{Control, Setting},
    peripherals::between,
};

/// Marks the answers to this app's questions. Logitech's own software uses others.
const US: u8 = 0x0b;
/// Receivers for gaming devices, then the ones for up to six office devices.
const LIGHTSPEED: [u16; 8] = [
    0xc539, 0xc53a, 0xc53d, 0xc53f, 0xc541, 0xc545, 0xc547, 0xc54d,
];
const OFFICE: [u16; 3] = [0xc52b, 0xc532, 0xc548];

pub trait Wire {
    fn send(&self, report: &[u8]) -> bool;
    /// The next report, or None if none comes within ms.
    fn receive(&self, ms: i32) -> Option<Vec<u8>>;
}
pub struct Usb {
    pub dev: HidDevice,
    /// Takes the 64-byte reports of older keyboards.
    pub wide: Option<HidDevice>,
}
impl Wire for Usb {
    fn send(&self, report: &[u8]) -> bool {
        let dev = match report[0] {
            0x12 => self.wide.as_ref(),
            _ => Some(&self.dev),
        };
        dev.is_some_and(|d| d.write(report).is_ok())
    }
    fn receive(&self, ms: i32) -> Option<Vec<u8>> {
        let mut b = [0; 64];
        let n = self.dev.read_timeout(&mut b, ms).ok()?;
        (n > 0).then(|| b[..n].to_vec())
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Keyboard,
    Mouse,
    Headset,
    Other,
}
pub struct Logitech<W = Usb> {
    wire: W,
    /// Its number on the receiver, or 0xff.
    index: u8,
    /// Milliseconds to wait for an answer.
    patience: u64,
    pub name: String,
    pub kind: Kind,
    /// Tells two of the same model apart.
    pub unit: String,
}
/// The lights a device has, and how it takes their colors.
pub enum Glow {
    /// Feature, whether it's the newer one, and each light with the number of its steady effect.
    Zones(u8, bool, Vec<(u8, u8)>),
    /// Feature, and the number of each light.
    Keys(u8, Vec<u8>),
    /// Older keyboards.
    OldKeys(u8),
}
/// The keys of older keyboards, numbered as in HID.
fn old_keys() -> impl Iterator<Item = u8> {
    (0x04..=0x65).chain(0xe0..=0xe7)
}
impl Glow {
    /// Where each light is, from 0 at the left to 1 at the right.
    pub fn leds(&self) -> Vec<f64> {
        match self {
            Glow::Zones(_, _, zones) => spread(zones.len()),
            // Mice have a few numbered lights, not keys.
            Glow::Keys(_, zones) if zones.len() < 30 => spread(zones.len()),
            Glow::Keys(_, zones) => {
                let key = |&z: &u8| match z {
                    1..=0x61 => key_x(z + 3),
                    104..=111 => key_x(z - 104 + 0xe0),
                    _ => 0.5,
                };
                zones.iter().map(key).collect()
            }
            Glow::OldKeys(_) => old_keys().map(key_x).collect(),
        }
    }
}
impl<W: Wire> Logitech<W> {
    /// The device at this number, if one answers.
    pub fn meet(wire: W, index: u8) -> Result<Self, W> {
        let mut d = Self {
            wire,
            index,
            patience: 150,
            name: String::new(),
            kind: Kind::Other,
            unit: String::new(),
        };
        while d.wire.receive(0).is_some() {}
        if d.call(0, 1, &[0, 0, 0x5a]).is_none_or(|r| r[2] != 0x5a) {
            return Err(d.wire);
        }
        d.patience = 500;
        if let Some(f) = d.feature(0x0005) {
            let length = d.call(f, 0, &[]).map_or(0, |r| r[0].min(64));
            let mut name = vec![];
            while name.len() < length as usize {
                let Some(part) = d.call(f, 1, &[name.len() as u8]) else {
                    break;
                };
                name.extend(part);
            }
            name.truncate(length as usize);
            let name = String::from_utf8_lossy(&name);
            d.name = name
                .trim_matches(['\0', ' '])
                .trim_start_matches("Logitech ")
                .into();
            d.kind = match d.call(f, 2, &[]).map(|r| r[0]) {
                Some(0) => Kind::Keyboard,
                Some(3 | 5) => Kind::Mouse,
                Some(8) => Kind::Headset,
                _ => Kind::Other,
            };
        }
        Ok(d)
    }
    /// Asks a feature and waits for the answer.
    pub fn call(&self, feature: u8, function: u8, args: &[u8]) -> Option<[u8; 16]> {
        let mut p = [0; 20];
        p[..4].copy_from_slice(&[0x11, self.index, feature, function << 4 | US]);
        p[4..4 + args.len()].copy_from_slice(args);
        if !self.wire.send(&p) {
            return None;
        }
        let end = Instant::now() + Duration::from_millis(self.patience);
        loop {
            let left = end.saturating_duration_since(Instant::now()).as_millis() as i32;
            let r = self.wire.receive(left)?;
            if r.len() == 20 && r[..4] == p[..4] {
                return r[4..].try_into().ok();
            }
            // An error names the question in the next two bytes.
            if r.len() > 4
                && r[1] == self.index
                && [0x8f, 0xff].contains(&r[2])
                && r[3..5] == p[2..4]
            {
                return None;
            }
        }
    }
    /// The number this device gave a feature.
    pub fn feature(&self, id: u16) -> Option<u8> {
        let [high, low] = id.to_be_bytes();
        self.call(0, 0, &[high, low])
            .map(|r| r[0])
            .filter(|&f| f > 0)
    }
    pub fn battery(&self) -> Option<Level> {
        if let Some(f) = self.feature(0x1004) {
            let r = self.call(f, 1, &[])?;
            // Some only know critical, low, good and full.
            let rough = [(8, 100), (4, 50), (2, 20), (1, 5)];
            let rough = rough.iter().find(|(bit, _)| r[1] & bit > 0).map(|x| x.1);
            let level = if r[0] > 0 { r[0] } else { rough? };
            return Some((level.min(100), (1..=3).contains(&r[2])));
        }
        if let Some(f) = self.feature(0x1000) {
            let r = self.call(f, 0, &[])?;
            return Some((r[0], (1..=3).contains(&r[2]))).filter(|l| l.0 > 0);
        }
        // Mice and headsets that only tell their voltage. Straight lines between measured points.
        const CURVE: [(u16, u8); 6] = [
            (3320, 0),
            (3670, 5),
            (3740, 20),
            (3780, 30),
            (3830, 50),
            (4150, 100),
        ];
        for (id, charging) in [(0x1001, 0x80), (0x1f20, 2)] {
            if let Some(f) = self.feature(id) {
                let r = self.call(f, 0, &[])?;
                let volts = u16::from_be_bytes([r[0], r[1]]);
                return (volts > 3000).then(|| (between(volts, &CURVE), r[2] & charging > 0));
            }
        }
        None
    }
    /// What can be set on a headset, and what it is now.
    pub fn controls(&self) -> Vec<Control> {
        let control = |id, options, bands, value| Control {
            id,
            options,
            names: vec![],
            bands,
            value,
            note: "",
        };
        let level = || {
            let f = self.feature(0x8300)?;
            let now = self.call(f, 0, &[])?[0] as i16;
            Some(control(
                Setting::Sidetone,
                (0..=100).collect(),
                vec![],
                vec![now],
            ))
        };
        let equalizer = || {
            let f = self.feature(0x8310)?;
            let [count, range, _, least, most, ..] = self.call(f, 0, &[])?;
            // As many as fit in a command.
            let count = Some(count as usize).filter(|c| (1..=15).contains(c))?;
            let end = |value: u8, or: i16| if value == 0 { or } else { value as i8 as i16 };
            let (least, most) = (end(least, -(range as i16)), end(most, range as i16));
            let mut bands = vec![];
            while bands.len() < count {
                let part = self.call(f, 1, &[bands.len() as u8])?;
                let hertz = part[1..15].chunks(2);
                bands.extend(hertz.map(|b| u16::from_be_bytes([b[0], b[1]])));
            }
            bands.truncate(count);
            let gains = self.call(f, 2, &[0])?;
            // It counts whole decibels.
            let value = gains[..count].iter().map(|g| *g as i8 as i16 * 2).collect();
            let options = (least..=most).map(|g| g * 2).collect();
            Some(control(Setting::Eq, options, bands, value))
        };
        let off = || {
            let f = self.power_off()?;
            let now = self.call(f, 1, &[])?[0] as i16;
            let options = vec![0, 5, 10, 15, 30, 45, 60, 90];
            Some(control(Setting::Off, options, vec![], vec![now]))
        };
        [level(), equalizer(), off()]
            .into_iter()
            .flatten()
            .collect()
    }
    /// The first version of this feature only measures the battery.
    fn power_off(&self) -> Option<u8> {
        let r = self.call(0, 0, &[0x1f, 0x20])?;
        (r[0] > 0 && r[2] >= 2).then_some(r[0])
    }
    /// False if it doesn't have that setting, or didn't take the value.
    pub fn set(&self, s: Setting, value: &[i16]) -> bool {
        let Some(control) = self.controls().into_iter().find(|c| c.id == s) else {
            return false;
        };
        let (feature, function) = match s {
            Setting::Sidetone => (self.feature(0x8300), 1),
            Setting::Eq => (self.feature(0x8310), 3),
            Setting::Off => (self.power_off(), 2),
            _ => return false,
        };
        let args: Vec<u8> = match s {
            Setting::Eq => {
                let gains = value.iter().map(|half| (half / 2) as u8);
                [2].into_iter().chain(gains).collect()
            }
            _ => value.iter().map(|v| *v as u8).collect(),
        };
        control.takes(value) && feature.is_some_and(|f| self.call(f, function, &args).is_some())
    }
    /// Finds the lights and takes them over.
    pub fn lights(&self) -> Option<Glow> {
        // Two generations of the same: steady colors on a few zones.
        let zones = if let Some(f) = self.feature(0x8071) {
            let count = self.call(f, 0, &[0xff, 0xff, 0])?[2];
            let steady = |zone| {
                let effects = self.call(f, 0, &[zone, 0xff])?[4];
                (0..effects).find(|&e| {
                    let r = self.call(f, 0, &[zone, e, 0, 0]);
                    r.is_some_and(|r| r[2..4] == [0, 1])
                })
            };
            let list = (0..count).filter_map(|z| Some((z, steady(z)?))).collect();
            self.call(f, 5, &[1, 3, 5])?;
            Some(Glow::Zones(f, true, list))
        } else if let Some(f) = self.feature(0x8070) {
            let count = self.call(f, 0, &[])?[0];
            let steady = |zone| {
                let effects = self.call(f, 1, &[zone])?[3];
                (0..effects).find(|&e| {
                    let r = self.call(f, 2, &[zone, e]);
                    r.is_some_and(|r| r[2..4] == [0, 1])
                })
            };
            let list = (0..count).filter_map(|z| Some((z, steady(z)?))).collect();
            self.call(f, 8, &[1, 1])?;
            Some(Glow::Zones(f, false, list))
        } else {
            None
        };
        if let Some(f) = self.feature(0x8081) {
            // Key colors only show over a steady effect.
            if let Some(zones) = &zones {
                self.paint(zones, &[], &vec![[0; 3]; zones.leds().len()]);
            }
            let mut list = vec![];
            for page in 0..3u8 {
                let r = self.call(f, 0, &[0, page, 0])?;
                let set = |i: &usize| r[2 + i / 8] >> (i % 8) & 1 == 1;
                list.extend((0..112).filter(set).map(|i| page as usize * 112 + i));
            }
            let list = list.into_iter().filter_map(|z| u8::try_from(z).ok());
            return Some(Glow::Keys(f, list.collect()));
        }
        if let Some(f) = self.feature(0x8080) {
            return Some(Glow::OldKeys(f));
        }
        zones.filter(|z| !z.leds().is_empty())
    }
    /// Shows the colors that differ from the ones shown before. False if the device is gone.
    pub fn paint(&self, glow: &Glow, before: &[[u8; 3]], colors: &[[u8; 3]]) -> bool {
        let new = |i: &usize| before.get(*i) != colors.get(*i);
        let new: Vec<usize> = (0..colors.len()).filter(new).collect();
        match glow {
            Glow::Zones(f, newer, zones) => new.iter().all(|&i| {
                let ((zone, effect), [r, g, b]) = (zones[i], colors[i]);
                let lit = if colors[i] == [0; 3] { 0 } else { 2 };
                // The bytes after these stay 0: the last would save it on the device.
                let function = if *newer { 1 } else { 3 };
                let args = [zone, effect, r, g, b, lit];
                self.call(*f, function, &args).is_some()
            }),
            Glow::Keys(f, zones) => {
                let sent = new.chunks(4).all(|part| {
                    let mut p = vec![0x11, self.index, *f, 1 << 4 | US];
                    for &i in part {
                        let [r, g, b] = colors[i];
                        p.extend([zones[i], r, g, b]);
                    }
                    p.resize(20, 0);
                    self.wire.send(&p)
                });
                sent && self.call(*f, 7, &[]).is_some()
            }
            Glow::OldKeys(f) => {
                let keys: Vec<u8> = old_keys().collect();
                let sent = new.chunks(14).all(|part| {
                    let mut p = vec![0x12, self.index, *f, 3 << 4 | US, 0, 1, 0, part.len() as u8];
                    for &i in part {
                        let [r, g, b] = colors[i];
                        p.extend([keys[i], r, g, b]);
                    }
                    p.resize(64, 0);
                    self.wire.send(&p)
                });
                sent && self.call(*f, 5, &[]).is_some()
            }
        }
    }
    /// Gives the lights back to the device.
    pub fn release(&self) {
        if let Some(f) = self.feature(0x8071) {
            self.call(f, 5, &[1, 0, 0]);
        } else if let Some(f) = self.feature(0x8070) {
            self.call(f, 8, &[0, 0]);
        }
    }
}
fn collection(d: &DeviceInfo) -> bool {
    d.vendor_id() == 0x046d
        && match d.usage_page() {
            0xff00 => d.usage() == 2,
            0xff43 => d.usage() & 0xff == 2,
            _ => false,
        }
}
/// How many Logitech devices and receivers are plugged in.
pub fn logitech_count(api: &HidApi) -> usize {
    api.device_list().filter(|d| collection(d)).count()
}
/// Every Logitech device that answers. The office receivers' devices have batteries but no lights.
pub fn logitech(api: &HidApi, office: bool) -> Vec<Logitech> {
    let mut found = vec![];
    let plug = |d: &DeviceInfo| unit(&d.path().to_string_lossy());
    for d in api.device_list().filter(|d| collection(d)) {
        let numbers = match d.product_id() {
            p if LIGHTSPEED.contains(&p) => 1..=2,
            p if OFFICE.contains(&p) && !office => continue,
            p if OFFICE.contains(&p) => 1..=6,
            _ => 0xff..=0xff,
        };
        for index in numbers {
            let wide = api.device_list().find(|w| {
                (w.vendor_id(), w.usage_page(), plug(w)) == (d.vendor_id(), d.usage_page(), plug(d))
                    && w.usage() & 0xff == 4
            });
            let Ok(dev) = d.open_device(api) else {
                continue;
            };
            let wide = wide.and_then(|w| w.open_device(api).ok());
            if let Ok(mut device) = Logitech::meet(Usb { dev, wide }, index) {
                device.unit = format!("{} {index}", plug(d));
                if !device.name.is_empty() {
                    found.push(device);
                }
            }
        }
    }
    found
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Answers like a wireless mouse with two lights, and keeps the colors it's told.
    #[derive(Default)]
    struct Mouse {
        answers: RefCell<Vec<Vec<u8>>>,
        shown: RefCell<Vec<Vec<u8>>>,
        claimed: RefCell<Vec<u8>>,
    }
    impl Wire for &Mouse {
        fn send(&self, p: &[u8]) -> bool {
            assert_eq!((p.len(), p[0], p[1]), (20, 0x11, 1));
            let args = &p[4..];
            let mut r = [0; 16];
            match (p[2], p[3] >> 4) {
                (0, 0) => {
                    r[0] = match [args[0], args[1]] {
                        [0x00, 0x05] => 4,
                        [0x10, 0x04] => 5,
                        [0x80, 0x70] => 6,
                        _ => 0,
                    }
                }
                (0, 1) => r[2] = args[2],
                (4, 0) => r[0] = 21,
                (4, 1) => {
                    let name = b"Logitech G Pro Wireless";
                    let part = &name[args[0] as usize..];
                    let n = part.len().min(16);
                    r[..n].copy_from_slice(&part[..n]);
                }
                (4, 2) => r[0] = 3,
                (5, 1) => r[..3].copy_from_slice(&[64, 4, 1]),
                (6, 0) => r[0] = 2,
                (6, 1) => r[3] = 3,
                // Off, steady, breathing.
                (6, 2) => r[3] = args[1],
                (6, 3) => self.shown.borrow_mut().push(args.to_vec()),
                (6, 8) => *self.claimed.borrow_mut() = args[..2].to_vec(),
                other => panic!("{other:?}"),
            }
            let mut answers = self.answers.borrow_mut();
            // What another program asked comes in between.
            answers.push([&p[..3], &[p[3] ^ 1], &[9; 16][..]].concat());
            answers.push([&p[..4], &r[..]].concat());
            true
        }
        fn receive(&self, _: i32) -> Option<Vec<u8>> {
            let mut answers = self.answers.borrow_mut();
            (!answers.is_empty()).then(|| answers.remove(0))
        }
    }
    #[test]
    fn a_device_says_what_it_has() {
        let mouse = Mouse::default();
        let d = Logitech::meet(&mouse, 1).ok().unwrap();
        // The name is cut at the length it gave.
        assert_eq!((d.name.as_str(), d.kind), ("G Pro Wirele", Kind::Mouse));
        assert_eq!(d.battery(), Some((64, true)));
        let glow = d.lights().unwrap();
        assert_eq!(*mouse.claimed.borrow(), [1, 1]);
        assert_eq!(glow.leds(), [0.0, 1.0]);
        let (red, off) = ([255, 0, 0], [0; 3]);
        assert!(d.paint(&glow, &[], &[red, off]));
        assert!(d.paint(&glow, &[red, off], &[red, red]));
        let shown: Vec<_> = mouse
            .shown
            .borrow()
            .iter()
            .map(|p| p[..7].to_vec())
            .collect();
        assert_eq!(
            shown,
            [
                [0, 1, 255, 0, 0, 2, 0],
                [1, 1, 0, 0, 0, 0, 0],
                [1, 1, 255, 0, 0, 2, 0]
            ]
        );
        // Nothing may be saved on the device.
        assert!(mouse
            .shown
            .borrow()
            .iter()
            .all(|p| p[6..].iter().all(|&b| b == 0)));
        d.release();
        assert_eq!(*mouse.claimed.borrow(), [0, 0]);
    }
    /// A headset with a sidetone, auto power-off and five equalizer bands.
    #[derive(Default)]
    struct Headset {
        answers: RefCell<Vec<Vec<u8>>>,
        written: RefCell<Vec<Vec<u8>>>,
        old: bool,
    }
    impl Wire for &Headset {
        fn send(&self, p: &[u8]) -> bool {
            let args = &p[4..];
            let mut r = [0; 16];
            match (p[2], p[3] >> 4) {
                (0, 0) => {
                    // Its number, and the feature's version.
                    (r[0], r[2]) = match [args[0], args[1]] {
                        [0x83, 0x00] => (4, 0),
                        [0x1f, 0x20] => (5, if self.old { 1 } else { 2 }),
                        [0x83, 0x10] => (6, 0),
                        _ => (0, 0),
                    }
                }
                (0, 1) => r[2] = args[2],
                (4, 0) => r[0] = 35,
                (5, 1) => r[0] = 20,
                // Up to 12 dB, and the same down.
                (6, 0) => r[..2].copy_from_slice(&[5, 12]),
                (6, 1) => r[1..11].copy_from_slice(&[0, 80, 0, 240, 2, 0xee, 8, 0xca, 0x19, 0x64]),
                (6, 2) => r[..5].copy_from_slice(&[0, 3, 0, 0, 0xf4]),
                (4, 1) | (5, 2) | (6, 3) => self.written.borrow_mut().push(p[2..].to_vec()),
                other => panic!("{other:?}"),
            }
            let mut answers = self.answers.borrow_mut();
            answers.push([&p[..4], &r[..]].concat());
            true
        }
        fn receive(&self, _: i32) -> Option<Vec<u8>> {
            let mut answers = self.answers.borrow_mut();
            (!answers.is_empty()).then(|| answers.remove(0))
        }
    }
    #[test]
    fn a_headset_says_what_can_be_set() {
        let headset = Headset::default();
        let d = Logitech::meet(&headset, 1).ok().unwrap();
        let found = d.controls();
        let values: Vec<_> = found.iter().map(|c| (c.id, c.value.clone())).collect();
        assert_eq!(
            values,
            [
                (Setting::Sidetone, vec![35]),
                (Setting::Eq, vec![0, 6, 0, 0, -24]),
                (Setting::Off, vec![20])
            ]
        );
        assert_eq!(found[1].bands, [80, 240, 750, 2250, 6500]);
        assert_eq!((found[1].options[0], found[1].options[1]), (-24, -22));
        assert!(headset.written.borrow().is_empty());
        assert!(d.set(Setting::Sidetone, &[50]));
        assert!(d.set(Setting::Off, &[0]));
        assert!(d.set(Setting::Eq, &[2, 0, 0, 0, -24]));
        // Not what it has, or more than it takes.
        assert!(!d.set(Setting::Noise, &[1]));
        assert!(!d.set(Setting::Sidetone, &[101]));
        assert!(!d.set(Setting::Eq, &[2, 0]));
        let written = headset.written.borrow();
        let written: Vec<_> = written.iter().map(|p| p[2..8].to_vec()).collect();
        assert_eq!(
            written,
            [
                [50, 0, 0, 0, 0, 0],
                [0, 0, 0, 0, 0, 0],
                [2, 1, 0, 0, 0, 0xf4]
            ]
        );
        // Older ones only measure their battery there.
        let old = Headset {
            old: true,
            ..Default::default()
        };
        let d = Logitech::meet(&old, 1).ok().unwrap();
        assert!(d.controls().iter().all(|c| c.id != Setting::Off));
    }
}
