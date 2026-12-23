//! Logitech's newer wireless headsets. Their receiver has numbered features of its own, and one of
//! them passes questions on to the headset. Facts are from github.com/Sapd/HeadsetControl.
use super::*;
use crate::{
    audio::{self, Audio, Setting},
    peripherals::padded,
};

pub struct Centurion<W = Usb> {
    wire: W,
    audio: Audio,
    /// The number of the feature that passes questions on.
    bridge: u8,
}
/// How long the headset may take to answer over the air.
const PATIENCE: Duration = Duration::from_millis(1000);
impl<W: Wire> Centurion<W> {
    /// Finds out how to reach the headset. None if the receiver doesn't answer.
    pub fn meet(wire: W, audio: Audio) -> Option<Self> {
        let mut c = Self {
            wire,
            audio,
            bridge: 0,
        };
        while c.wire.receive(0).is_some() {}
        c.send(&[0, 1, 0, 3]);
        let end = Instant::now() + PATIENCE;
        loop {
            let r = c.receive(end)?;
            if r.len() > 2 && r[..2] == [0, 1] {
                c.bridge = r[2];
                return (c.bridge > 0).then_some(c);
            }
        }
    }
    fn prefix(&self) -> &'static [u8] {
        if self.audio == Audio::GProX2 {
            &[0x51]
        } else {
            &[0x50, 0x23]
        }
    }
    fn send(&self, payload: &[u8]) -> bool {
        let head = [payload.len() as u8 + 1, 0];
        let p = [self.prefix(), &head, payload].concat();
        self.wire.send(&padded(&p, 64))
    }
    fn receive(&self, end: Instant) -> Option<Vec<u8>> {
        loop {
            let left = end.saturating_duration_since(Instant::now()).as_millis() as i32;
            let r = self.wire.receive(left)?;
            let payload = r.strip_prefix(self.prefix()).and_then(|r| {
                let length = *r.first()? as usize;
                r.get(2..length + 1)
            });
            if let Some(payload) = payload {
                return Some(payload.into());
            }
        }
    }
    /// Asks the headset's feature with this number.
    fn pass_on(&self, feature: u8, function: u8, args: &[u8]) -> Option<Vec<u8>> {
        let question = [&[0, feature, function | 1], args].concat();
        let head = [self.bridge, 0x11, 0, question.len() as u8];
        if !self.send(&[&head[..], &question].concat()) {
            return None;
        }
        let end = Instant::now() + PATIENCE;
        loop {
            let r = self.receive(end)?;
            if r.len() < 4 || r[0] != self.bridge {
                continue;
            }
            // The headset is off.
            if r[1] == 0 && r[3] == 0 {
                return None;
            }
            if r[1] == 0x10 && r.len() > 6 && r[4] == 0 {
                if r[5] == feature && r[6] == function | 1 {
                    return Some(r[7..].into());
                }
                // It refused.
                if r[5..7] == [0xff, feature] {
                    return None;
                }
            }
        }
    }
    fn call(&self, id: u16, function: u8, args: &[u8]) -> Option<Vec<u8>> {
        let number = *self.pass_on(0, 0, &id.to_be_bytes())?.first()?;
        if number == 0 {
            return None;
        }
        self.pass_on(number, function, args)
    }
    pub fn battery(&self) -> Option<Level> {
        let r = self.call(0x0104, 0, &[])?;
        Some((*r.first()?, matches!(r.get(2), Some(1 | 2))))
    }
    /// What a setting is now, for those the headset tells.
    pub fn value(&self, s: Setting) -> Option<i16> {
        let (id, at) = match s {
            Setting::Sidetone => (0x0604, 3),
            Setting::Off => (0x0108, 0),
            Setting::MicNoise => (0x0602, 0),
            Setting::Limiter => (0x060d, 0),
            _ => return None,
        };
        let value = *self.call(id, 0, &[])?.get(at)? as i16;
        // Any number of minutes can be set in Logitech's app.
        let fits = s == Setting::Off || self.audio.control(s).takes(&[value]);
        fits.then_some(value)
    }
    /// False if the headset doesn't have it or didn't answer.
    pub fn set(&self, s: Setting, value: &[i16]) -> bool {
        self.change(s, value).is_some()
    }
    fn change(&self, s: Setting, value: &[i16]) -> Option<Vec<u8>> {
        let n = *value.first()? as u8;
        match s {
            Setting::Sidetone => {
                // Older firmware says less and takes less.
                let older = self.audio == Audio::GProX2 && self.call(0x0604, 0, &[])?.len() < 4;
                let mic = if self.audio == Audio::G325 { 0 } else { 1 };
                let args: &[u8] = if older { &[1, n] } else { &[mic, 0xff, n] };
                self.call(0x0604, 0x10, args)
            }
            Setting::Off if self.audio == Audio::G522 => {
                // The other two stay as they are.
                let now = self.call(0x0108, 0, &[])?;
                self.call(0x0108, 0x10, &[n, *now.get(1)?, *now.get(2)?])
            }
            Setting::Off => self.call(0x0108, 0x10, &[n]),
            Setting::MicNoise => self.call(0x0602, 0x10, &[n]),
            Setting::Limiter => self.call(0x060d, 0x10, &[n]),
            Setting::Voice => self.call(0x060b, 0x50, &[0, n]),
            Setting::Eq => {
                let args = [&[0; 3], &audio::logitech_bands(value)[..]].concat();
                self.call(0x020d, 0x20, &args)
            }
            _ => None,
        }
    }
}
/// The headset of the list, if it's one of these and its receiver answers.
pub fn centurion(d: &Device, api: &HidApi) -> Option<Centurion> {
    let audio = d.audio.filter(|a| a.centurion())?;
    let dev = open_place(api, &d.usb, Some(&[audio.place()]))?;
    Centurion::meet(Usb { dev, wide: None }, audio)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Answers like the receiver of one of these headsets.
    struct Fake {
        prefix: &'static [u8],
        answers: RefCell<Vec<Vec<u8>>>,
        written: RefCell<Vec<(u8, u8, Vec<u8>)>>,
        on: bool,
        /// How much it says about the sidetone.
        sidetone: usize,
    }
    impl Fake {
        fn new(prefix: &'static [u8]) -> Self {
            Self {
                prefix,
                answers: Default::default(),
                written: Default::default(),
                on: true,
                sidetone: 4,
            }
        }
        fn answer(&self, payload: &[u8]) {
            let head = [payload.len() as u8 + 1, 0];
            let r = [self.prefix, &head, payload].concat();
            self.answers.borrow_mut().push(padded(&r, 64));
        }
    }
    impl Wire for &Fake {
        fn send(&self, p: &[u8]) -> bool {
            assert_eq!(p.len(), 64);
            let p = p.strip_prefix(self.prefix).unwrap();
            let payload = &p[2..p[0] as usize + 1];
            // Something else it says on its own.
            self.answer(&[7, 0x20, 1]);
            if payload == [0, 1, 0, 3] {
                self.answer(&[0, 1, 5, 0, 0]);
                return true;
            }
            assert_eq!(payload[..3], [5, 0x11, 0]);
            assert_eq!(payload[3] as usize, payload.len() - 4);
            self.answer(&[5, 0x11, 0]);
            if !self.on {
                self.answer(&[5, 0, 0, 0]);
                return true;
            }
            let (feature, function, args) = (payload[5], payload[6], &payload[7..]);
            let data = match (feature, function) {
                (0, 1) => match u16::from_be_bytes([args[0], args[1]]) {
                    0x0104 => vec![10, 0, 0],
                    0x0604 => vec![11, 0, 0],
                    0x0108 => vec![12, 0, 0],
                    0x0602 => vec![13, 0, 0],
                    0x060d => vec![14, 0, 0],
                    0x060b => vec![15, 0, 0],
                    0x020d => vec![16, 0, 0],
                    _ => vec![0, 0, 0],
                },
                (10, 1) => vec![62, 0, 1],
                (11, 1) => [1, 1, 0xff, 7][..self.sidetone].into(),
                (12, 1) => vec![25, 3, 4],
                (13 | 14, 1) => vec![1],
                _ => {
                    let write = (feature, function, args.to_vec());
                    self.written.borrow_mut().push(write);
                    vec![]
                }
            };
            let n = data.len() as u8 + 3;
            self.answer(&[&[5, 0x10, 0, n, 0, feature, function], &data[..]].concat());
            true
        }
        fn receive(&self, _: i32) -> Option<Vec<u8>> {
            let mut answers = self.answers.borrow_mut();
            (!answers.is_empty()).then(|| answers.remove(0))
        }
    }
    #[test]
    fn it_reaches_the_headset_through_its_receiver() {
        let fake = Fake::new(&[0x50, 0x23]);
        let h = Centurion::meet(&fake, Audio::G522).unwrap();
        assert_eq!(h.battery(), Some((62, true)));
        assert_eq!(h.value(Setting::Sidetone), Some(7));
        assert_eq!(h.value(Setting::Off), Some(25));
        assert_eq!(h.value(Setting::Voice), None);
        assert!(h.set(Setting::Sidetone, &[4]));
        // It keeps what else is in there.
        assert!(h.set(Setting::Off, &[30]));
        assert!(h.set(Setting::Voice, &[1]));
        let mut curve = [0; 10];
        (curve[0], curve[9]) = (-12, 1);
        assert!(h.set(Setting::Eq, &curve));
        assert!(!h.set(Setting::Noise, &[1]));
        let written = fake.written.take();
        assert_eq!(
            written[..3],
            [
                (11, 0x11, vec![1, 0xff, 4]),
                (12, 0x11, vec![30, 3, 4]),
                (15, 0x51, vec![0, 1])
            ]
        );
        let (feature, function, args) = &written[3];
        assert_eq!((*feature, *function, args.len()), (16, 0x21, 53));
        assert_eq!(args[..8], [0, 0, 0, 0, 20, 22, 0, 0]);
        assert_eq!(args[48..], [0x4e, 0x20, 22, 0, 130]);
    }
    #[test]
    fn models_differ() {
        let fake = Fake::new(&[0x50, 0x23]);
        let h = Centurion::meet(&fake, Audio::G325).unwrap();
        assert_eq!(h.value(Setting::MicNoise), Some(1));
        assert_eq!(h.value(Setting::Limiter), Some(1));
        assert!(h.set(Setting::Sidetone, &[4]) && h.set(Setting::Off, &[30]));
        assert!(h.set(Setting::MicNoise, &[0]) && h.set(Setting::Limiter, &[1]));
        assert_eq!(
            fake.written.take(),
            [
                (11, 0x11, vec![0, 0xff, 4]),
                (12, 0x11, vec![30]),
                (13, 0x11, vec![0]),
                (14, 0x11, vec![1])
            ]
        );
        let mut fake = Fake::new(&[0x51]);
        for (sidetone, args) in [(4, vec![1, 0xff, 80]), (2, vec![1, 80])] {
            fake.sidetone = sidetone;
            let h = Centurion::meet(&fake, Audio::GProX2).unwrap();
            assert!(h.set(Setting::Sidetone, &[80]));
            assert_eq!(fake.written.take(), [(11, 0x11, args)]);
        }
    }
    #[test]
    fn a_headset_that_is_off_says_nothing() {
        let mut fake = Fake::new(&[0x50, 0x23]);
        fake.on = false;
        let h = Centurion::meet(&fake, Audio::G522).unwrap();
        assert_eq!(h.battery(), None);
        assert!(!h.set(Setting::Sidetone, &[4]));
    }
    #[test]
    fn listed_ones_have_a_command_for_each_setting() {
        let mut found = 0;
        for d in HEADSETS.iter() {
            let Some(audio) = d.audio.filter(|a| a.centurion()) else {
                continue;
            };
            let prefix: &[u8] = match audio {
                Audio::GProX2 => &[0x51],
                _ => &[0x50, 0x23],
            };
            let fake = Fake::new(prefix);
            let h = Centurion::meet(&fake, audio).unwrap();
            for &s in &d.can {
                let value = vec![0; audio.control(s).bands.len().max(1)];
                assert!(h.set(s, &value), "{} {s:?}", d.name);
            }
            found += 1;
        }
        assert_eq!(found, 4);
    }
}
