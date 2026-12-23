//! DPI, polling rate and buttons of Logitech mice. Gaming mice keep them in profiles in their own
//! memory, each closed by a checksum. Only the profile that is on is changed, and only the bytes that
//! differ. Mice without profiles take one DPI, which they forget when they're turned off.
use super::*;
use crate::tuning::*;

const PROFILES: u16 = 0x8100;
const SENSOR: u16 = 0x2201;
/// Where a profile has its parts.
const STAGES: usize = 3;
const BUTTONS: usize = 32;

/// The profile that is on.
struct Profile {
    sector: [u8; 2],
    buttons: usize,
    data: Vec<u8>,
}
/// The checksum in the last two bytes: CRC-CCITT.
fn checksum(data: &[u8]) -> [u8; 2] {
    let bit = |crc: u16, _| crc << 1 ^ if crc & 0x8000 > 0 { 0x1021 } else { 0 };
    let byte = |crc: u16, b: &u8| (0..8).fold(crc ^ (*b as u16) << 8, bit);
    data.iter().fold(0xffff, byte).to_be_bytes()
}
fn whole(data: &[u8]) -> bool {
    let (rest, sum) = data.split_at(data.len() - 2);
    checksum(rest) == sum
}
fn does(b: &[u8]) -> u16 {
    match *b {
        [0x80, 1, high, low] => match u16::from_be_bytes([high, low]) {
            mask @ (1 | 2 | 4 | 8 | 16) => mask.trailing_zeros() as u16 + 1,
            _ => OTHER,
        },
        [0x80, 2, 0, key] if key > 0 => KEY | key as u16,
        [0x80, 2, held, 0] if held.is_power_of_two() => KEY | (0xe0 + held.trailing_zeros() as u16),
        [0xff, ..] | [0x90, 0, ..] => OFF,
        [0x90, 5, ..] => DPI,
        [0x90, 0x10, ..] => DOWN,
        [0x90, 0x11, ..] => UP,
        _ => OTHER,
    }
}
fn binding(does: u16) -> [u8; 4] {
    match does {
        OFF => [0xff; 4],
        1..=5 => [0x80, 1, 0, 1 << (does - 1)],
        DPI => [0x90, 5, 0, 0],
        UP => [0x90, 0x11, 0, 0],
        DOWN => [0x90, 0x10, 0, 0],
        held if held >= KEY | 0xe0 => [0x80, 2, 1 << (held - (KEY | 0xe0)), 0],
        key => [0x80, 2, 0, key as u8],
    }
}
fn stages(data: &[u8]) -> Vec<u16> {
    let all = data[STAGES..STAGES + 10].chunks(2);
    all.map(|b| u16::from_le_bytes([b[0], b[1]]))
        .take_while(|x| !matches!(x, 0 | 0xffff))
        .collect()
}
impl<W: Wire> Logitech<W> {
    fn sector(&self, feature: u8, sector: [u8; 2], size: usize) -> Option<Vec<u8>> {
        let mut data = vec![0; size];
        for at in (0..size).step_by(16) {
            // It doesn't read past its end.
            let at = at.min(size - 16);
            let [high, low] = (at as u16).to_be_bytes();
            let part = self.call(feature, 5, &[sector[0], sector[1], high, low])?;
            data[at..at + 16].copy_from_slice(&part);
        }
        Some(data)
    }
    /// Err if the mouse has profiles, but none the app can change.
    fn profile(&self, feature: u8) -> Option<Result<Profile, &'static str>> {
        let d = self.call(feature, 0, &[])?;
        let size = u16::from_be_bytes([d[7], d[8]]) as usize;
        let known = d[0] == 1 && (1..=5).contains(&d[1]) && d[2] == 1;
        if !known || !(128..=256).contains(&size) {
            return Some(Err("The app doesn't know this mouse's profiles yet."));
        }
        if self.call(feature, 2, &[])?[0] != 1 {
            return Some(Err(
                "G HUB has turned this mouse's own profile off. Turn on On-Board Memory Mode there.",
            ));
        }
        let on = self.call(feature, 4, &[])?;
        let sector = [on[0], on[1]];
        // 1 in front is a profile that can't be changed.
        if sector[0] != 0 || sector[1] == 0 {
            return Some(Err(
                "This mouse uses its built-in profile. Save one to the mouse in G HUB first.",
            ));
        }
        let data = self.sector(feature, sector, size)?;
        if !whole(&data) || stages(&data).is_empty() {
            return Some(Err("This mouse's profile can't be read."));
        }
        Some(Ok(Profile {
            sector,
            buttons: d[5].min(16) as usize,
            data,
        }))
    }
    /// The least and most DPI, and the step between.
    fn dpi_range(&self, feature: u8) -> Option<[u16; 3]> {
        let r = self.call(feature, 1, &[0])?;
        let list = r[1..15].chunks(2).map(|b| u16::from_be_bytes([b[0], b[1]]));
        let list: Vec<_> = list.take_while(|x| *x > 0).collect();
        match list[..] {
            [least, step, most] if step > 0xe000 => Some([least, most, step - 0xe000]),
            [least, next, .., most] => {
                let step = next.checked_sub(least).filter(|s| *s > 0)?;
                let even = list
                    .windows(2)
                    .all(|w| w[0].checked_add(step) == Some(w[1]));
                even.then_some([least, most, step])
            }
            _ => None,
        }
    }
    /// What can be set on a mouse, and what it is now.
    pub fn tuning(&self) -> Option<Tuning> {
        let sensor = self.feature(SENSOR);
        let range = sensor.and_then(|f| self.dpi_range(f));
        let dpi = |stages, active, most_stages, start| {
            let [least, most, step] = range?;
            Some(Stages {
                stages,
                active,
                count: [1, most_stages],
                least,
                most,
                step,
                start,
            })
        };
        let Some(feature) = self.feature(PROFILES) else {
            let r = self.call(sensor?, 2, &[0])?;
            let now = u16::from_be_bytes([r[1], r[2]]);
            let first = Some(u16::from_be_bytes([r[3], r[4]])).filter(|x| *x > 0);
            return Some(Tuning {
                dpi: dpi(vec![now], None, 1, vec![first.unwrap_or(1000)]),
                note: "The mouse forgets this when it's turned off.",
                ..Default::default()
            });
        };
        let p = match self.profile(feature)? {
            Ok(p) => p,
            Err(note) => {
                return Some(Tuning {
                    note,
                    ..Default::default()
                })
            }
        };
        // What it had when it was new.
        let first = self.sector(feature, [1, 1], p.data.len());
        let first = first.filter(|f| !stages(f).is_empty());
        let mine = stages(&p.data);
        let on = self.call(feature, 11, &[])?[0] as usize;
        let start = first.as_deref().map_or(vec![800], stages);
        let rates = self.feature(0x8060).and_then(|f| self.call(f, 0, &[]));
        let options: Vec<u16> = [125, 250, 500, 1000]
            .into_iter()
            .filter(|hz| rates.is_some_and(|r| r[0] >> (1000 / hz - 1) & 1 == 1))
            .collect();
        let polling = Knob {
            id: Dial::Polling,
            value: 1000u16.checked_div(p.data[0].into()),
            start: 1000,
            options,
        };
        let buttons = (0..p.buttons).map(|i| {
            let part = |d: &[u8]| does(&d[BUTTONS + 4 * i..][..4]);
            let start = first.as_deref().map(part).filter(|s| *s != OTHER);
            Button {
                id: i as u16,
                name: button_name(start.unwrap_or(OTHER), i + 1),
                does: part(&p.data),
                start,
            }
        });
        Some(Tuning {
            dpi: dpi(mine.clone(), Some(on.min(mine.len() - 1)), 5, start),
            knobs: Some(polling)
                .filter(|k| !k.options.is_empty())
                .into_iter()
                .collect(),
            buttons: buttons.collect(),
            does: (OFF..=DOWN).chain(keys()).collect(),
            ..Default::default()
        })
    }
    /// False if the mouse didn't take it.
    pub fn tune(&self, c: &Change) -> bool {
        self.try_tune(c).unwrap_or(false)
    }
    fn try_tune(&self, c: &Change) -> Option<bool> {
        let Some(feature) = self.feature(PROFILES) else {
            let [high, low] = c.dpi.as_ref()?.0.first()?.to_be_bytes();
            self.call(self.feature(SENSOR)?, 3, &[0, high, low])?;
            return Some(true);
        };
        let Profile {
            sector, mut data, ..
        } = self.profile(feature)?.ok()?;
        let before = data.clone();
        if let Some((stages, active)) = &c.dpi {
            for i in 0..5 {
                let x = stages.get(i).copied().unwrap_or(0).to_le_bytes();
                data[STAGES + 2 * i..][..2].copy_from_slice(&x);
            }
            data[1] = *active as u8;
            // The stage for a held button has to be one of them.
            data[2] = data[2].min(stages.len() as u8 - 1);
        }
        for (_, hertz) in &c.knobs {
            data[0] = (1000 / hertz) as u8;
        }
        for (id, does) in &c.buttons {
            data[BUTTONS + 4 * *id as usize..][..4].copy_from_slice(&binding(*does));
        }
        let end = data.len() - 2;
        let sum = checksum(&data[..end]);
        data[end..].copy_from_slice(&sum);
        // Memory wears, so nothing is written twice.
        if data != before {
            let [high, low] = (data.len() as u16).to_be_bytes();
            self.call(feature, 6, &[sector[0], sector[1], 0, 0, high, low])?;
            for part in data.chunks(16) {
                self.call(feature, 7, part)?;
            }
            self.call(feature, 8, &[])?;
            if self.sector(feature, sector, data.len())? != data {
                return Some(false);
            }
            // Loads what was written.
            self.call(feature, 3, &sector)?;
        }
        if let Some((_, active)) = &c.dpi {
            self.call(feature, 12, &[*active as u8])?;
        }
        Some(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// A gaming mouse with three buttons and one profile, or an office mouse without any.
    struct Mouse {
        answers: RefCell<Vec<Vec<u8>>>,
        memory: RefCell<Vec<u8>>,
        written: RefCell<Vec<Vec<u8>>>,
        dpi: RefCell<[u8; 2]>,
        profiles: bool,
        mode: u8,
        sector: [u8; 2],
    }
    fn profile() -> Vec<u8> {
        let mut data = vec![0xff; 255];
        data[..13].copy_from_slice(&[1, 1, 2, 0x90, 1, 0x20, 3, 0x40, 6, 0, 0, 0, 0]);
        data[32..44].copy_from_slice(&[0x80, 1, 0, 1, 0x80, 1, 0, 8, 0x90, 5, 0, 0]);
        let sum = checksum(&data[..253]);
        data[253..].copy_from_slice(&sum);
        data
    }
    fn mouse() -> Mouse {
        Mouse {
            answers: RefCell::default(),
            memory: RefCell::new(profile()),
            written: RefCell::default(),
            dpi: RefCell::new([3, 0xe8]),
            profiles: true,
            mode: 1,
            sector: [0, 1],
        }
    }
    impl Wire for &Mouse {
        fn send(&self, p: &[u8]) -> bool {
            let args = &p[4..];
            let mut r = [0; 16];
            let mut refuses = false;
            match (p[2], p[3] >> 4) {
                (0, 0) => {
                    r[0] = match [args[0], args[1]] {
                        [0x81, 0] if self.profiles => 4,
                        [0x22, 1] => 5,
                        [0x80, 0x60] if self.profiles => 6,
                        _ => 0,
                    }
                }
                (0, 1) => r[2] = args[2],
                (4, 0) => r[..9].copy_from_slice(&[1, 2, 1, 1, 1, 3, 16, 0, 255]),
                (4, 2) => r[0] = self.mode,
                (4, 4) => r[..2].copy_from_slice(&self.sector),
                (4, 5) => {
                    let at = u16::from_be_bytes([args[2], args[3]]) as usize;
                    refuses = at > 239;
                    // The built-in one is what the memory held at first.
                    let data = if args[0] == 1 {
                        profile()
                    } else {
                        self.memory.borrow().clone()
                    };
                    r.copy_from_slice(&data[at.min(239)..][..16]);
                }
                (4, 7) => {
                    let mut written = self.written.borrow_mut();
                    let part: usize = written.iter().filter(|w| w[0] == 7).count();
                    let mut memory = self.memory.borrow_mut();
                    for (i, b) in args.iter().enumerate() {
                        if let Some(m) = memory.get_mut(part * 16 + i) {
                            *m = *b;
                        }
                    }
                    written.push([&[7], args].concat());
                }
                (4, 11) => r[0] = 1,
                (4, function @ (3 | 6 | 8 | 12)) => {
                    let mut written = self.written.borrow_mut();
                    written.push([&[function], args].concat());
                }
                // 100 to 25600 in steps of 50.
                (5, 1) => r[1..7].copy_from_slice(&[0, 100, 0xe0, 50, 0x64, 0]),
                (5, 2) => {
                    r[1..3].copy_from_slice(&*self.dpi.borrow());
                    r[3..5].copy_from_slice(&[3, 0xe8]);
                }
                (5, 3) => *self.dpi.borrow_mut() = [args[1], args[2]],
                // 1, 2 and 8 ms.
                (6, 0) => r[0] = 0b1000_0011,
                other => panic!("{other:?}"),
            }
            let mut answers = self.answers.borrow_mut();
            answers.push(if refuses {
                vec![0x11, 1, 0xff, p[2], p[3], 2]
            } else {
                [&p[..4], &r[..]].concat()
            });
            true
        }
        fn receive(&self, _: i32) -> Option<Vec<u8>> {
            let mut answers = self.answers.borrow_mut();
            (!answers.is_empty()).then(|| answers.remove(0))
        }
    }
    #[test]
    fn a_profile_is_changed_and_nothing_else() {
        assert_eq!(checksum(b"123456789"), [0x29, 0xb1]);
        let mouse = mouse();
        let d = Logitech::meet(&mouse, 1).ok().unwrap();
        let now = d.tuning().unwrap();
        let dpi = now.dpi.clone().unwrap();
        assert_eq!((dpi.stages, dpi.active), (vec![400, 800, 1600], Some(1)));
        assert_eq!((dpi.least, dpi.most, dpi.step), (100, 25600, 50));
        assert_eq!(now.knobs[0].options, [125, 500, 1000]);
        assert_eq!(now.knobs[0].value, Some(1000));
        let names: Vec<_> = now.buttons.iter().map(|b| &b.name[..]).collect();
        assert_eq!(names, ["Left button", "Back button", "DPI button"]);
        assert!(mouse.written.borrow().is_empty());

        let change = Change {
            dpi: Some((vec![800, 3200], 1)),
            knobs: vec![(Dial::Polling, 500)],
            buttons: vec![(1, KEY | 4), (2, KEY | 0xe1)],
        };
        assert_eq!(now.allows(&change), Ok(()));
        assert!(d.tune(&change));
        let memory = mouse.memory.borrow().clone();
        assert!(whole(&memory));
        assert_eq!(
            memory[..13],
            [2, 1, 1, 0x20, 3, 0x80, 0x0c, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            memory[32..44],
            [0x80, 1, 0, 1, 0x80, 2, 0, 4, 0x80, 2, 2, 0]
        );
        assert_eq!(memory[13..32], profile()[13..32]);
        assert_eq!(memory[44..253], profile()[44..253]);
        let written = mouse.written.borrow().clone();
        assert_eq!(written[0][..7], [6, 0, 1, 0, 0, 0, 255]);
        let order: Vec<_> = written.iter().map(|w| w[0]).collect();
        assert_eq!(order[1..17], [7; 16]);
        assert_eq!(order[17..], [8, 3, 12]);
        assert_eq!(written[18][..3], [3, 0, 1]);
        assert!(d.tuning().unwrap().has(&change));
        // The same again isn't written to its memory.
        mouse.written.borrow_mut().clear();
        assert!(d.tune(&change));
        assert_eq!(mouse.written.borrow().len(), 1);
    }
    #[test]
    fn profiles_it_should_not_touch() {
        let mut damaged = mouse();
        damaged.memory.get_mut()[40] ^= 1;
        let host = Mouse { mode: 2, ..mouse() };
        let built_in = Mouse {
            sector: [1, 1],
            ..mouse()
        };
        let change = Change {
            knobs: vec![(Dial::Polling, 500)],
            ..Default::default()
        };
        for mouse in [damaged, host, built_in] {
            let d = Logitech::meet(&mouse, 1).ok().unwrap();
            let now = d.tuning().unwrap();
            assert!(!now.note.is_empty() && now.buttons.is_empty() && now.dpi.is_none());
            assert!(!d.tune(&change));
            assert!(mouse.written.borrow().is_empty());
        }
    }
    #[test]
    fn an_office_mouse_takes_one_dpi() {
        let mouse = Mouse {
            profiles: false,
            ..mouse()
        };
        let d = Logitech::meet(&mouse, 1).ok().unwrap();
        let now = d.tuning().unwrap();
        let dpi = now.dpi.clone().unwrap();
        assert_eq!((dpi.stages, dpi.count), (vec![1000], [1, 1]));
        let change = Change {
            dpi: Some((vec![1600], 0)),
            ..Default::default()
        };
        assert!(d.tune(&change));
        assert!(d.tuning().unwrap().has(&change));
    }
}
