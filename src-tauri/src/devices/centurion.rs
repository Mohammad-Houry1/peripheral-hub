//! Logitech's newer wireless headsets. Their receiver has numbered features of its own, and one of
//! them passes questions on to the headset. Facts are from github.com/Sapd/HeadsetControl and
//! github.com/pwr-Solaar/Solaar.
use super::*;
use crate::{
    audio::{self, Audio, Control, Setting},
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
        // In numbered parts if it's long, all but the last marked.
        let parts = payload.chunks(60);
        let last = parts.len() - 1;
        (0..).zip(parts).all(|(i, part)| {
            let more = (i < last) as u8;
            let head = [part.len() as u8 + 1, (i as u8) << 1 | more];
            let p = [self.prefix(), &head, part].concat();
            self.wire.send(&padded(&p, 64))
        })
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
        let [high, low] = (question.len() as u16).to_be_bytes();
        let head = [self.bridge, 0x11, high, low];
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
    /// Fills in what a setting is now, if the headset tells.
    pub fn read(&self, c: &mut Control) {
        if (self.audio, c.id) != (Audio::GProX2, Setting::Eq) {
            c.value = self.value(c.id).into_iter().collect();
        } else if let Some(bands) = self.bands() {
            c.bands = bands.iter().map(|b| hertz(*b)).collect();
            c.value = bands.iter().map(|b| b[2] as i8 as i16 * 2).collect();
        }
    }
    /// The G PRO X 2's equalizer, if it's like the one that is known.
    fn bands(&self) -> Option<Vec<Band>> {
        let r = self.call(0x0636, 0x10, &[0])?;
        let bands: Vec<Band> = r.get(2..22)?.as_chunks().0.into();
        let known = |b: &Band| (1..8000).contains(&hertz(*b));
        (r[1] == 5 && bands.iter().all(known)).then_some(bands)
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
            Setting::Eq if self.audio == Audio::GProX2 => {
                let mut bands = self.bands()?;
                for (band, half) in bands.iter_mut().zip(value) {
                    band[2] = (half / 2) as u8;
                }
                self.call(0x0636, 0x20, &curve(0, &bands))?;
                let done = self.bands()? == bands;
                // Kept for when it's turned on again. If only that fails, the curve still works.
                if done {
                    self.call(0x0636, 0x20, &curve(0x80, &bands));
                }
                done.then(Vec::new)
            }
            Setting::Eq => {
                let args = [&[0; 3], &audio::logitech_bands(value)[..]].concat();
                self.call(0x020d, 0x20, &args)
            }
            _ => None,
        }
    }
}
/// Hz in two bytes, the gain in decibels, and the width.
type Band = [u8; 4];
fn hertz(b: Band) -> u16 {
    u16::from_be_bytes([b[0], b[1]])
}
/// The command that sets the G PRO X 2's curve. The headset doesn't work it out, so its filters come
/// along: once for sound at 48 kHz and once for the microphone at 16 kHz.
fn curve(slot: u8, bands: &[Band]) -> Vec<u8> {
    let mut p = vec![slot, bands.len() as u8];
    p.extend(bands.concat());
    // The length of what follows, after two bytes that are always these for five bands.
    p.extend([5, 0x5a, 0xe3, 0, 3, 0x0e, 0, 2, 0, 0, 0]);
    p.extend(filters(1, 48_000.0, bands));
    p.extend(filters(2, 16_000.0, bands));
    p
}
/// A peak filter for each band, from the well-known Audio EQ Cookbook.
fn filters(kind: u8, rate: f64, bands: &[Band]) -> Vec<u8> {
    let peak = |b: &Band| {
        let gain = 10f64.powf(b[2] as i8 as f64 / 40.0);
        let (sin, cos) = (std::f64::consts::TAU * hertz(*b) as f64 / rate).sin_cos();
        let alpha = sin / (2.0 * (b[3] as f64).max(0.1));
        let all = 1.0 + alpha / gain;
        [
            1.0 + alpha * gain,
            -2.0 * cos,
            1.0 - alpha * gain,
            -2.0 * cos,
            1.0 - alpha / gain,
        ]
        .map(|v| v / all)
    };
    let peaks: Vec<_> = bands.iter().map(peak).collect();
    // Made smaller, so that none is too big for its number. The headset turns it up again by this.
    let scale = peaks.iter().map(|p| p[0].abs()).fold(1.0, f64::max) * 1.19;
    // 24 bits of a number with this many after the point, the upper half first.
    let number = |v: f64, point: i32| {
        let bits = (v * 2f64.powi(point)).round() as i32 & !0xff;
        let [a, b, c, d] = bits.to_le_bytes();
        [c, d, a, b]
    };
    let count = bands.len() as u16;
    let [low, high] = (count * 10 + 3).to_le_bytes();
    let mut all = vec![kind, 0, low, high];
    all.extend(count.to_le_bytes());
    for [b0, b1, b2, a1, a2] in peaks {
        all.extend(number(b0 / scale, 31));
        all.extend(number(b1 / scale, 30));
        all.extend(number(b2 / scale, 31));
        all.extend(number(a1, 30));
        all.extend(number(a2, 31));
    }
    all.extend(number(scale, 26));
    all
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
        /// The parts of a long question so far, and how many.
        parts: RefCell<(Vec<u8>, u8)>,
        /// The G PRO X 2's equalizer: Hz, gain and width of each band.
        bands: RefCell<Vec<u8>>,
    }
    const CURVE: [[u8; 4]; 5] = [
        [0, 80, 0, 1],
        [0, 240, 0, 1],
        [2, 0xee, 0, 1],
        [8, 0x98, 0xfd, 1],
        [0x19, 0xc8, 0, 1],
    ];
    impl Fake {
        fn new(prefix: &'static [u8]) -> Self {
            Self {
                prefix,
                answers: Default::default(),
                written: Default::default(),
                on: true,
                sidetone: 4,
                parts: Default::default(),
                bands: RefCell::new(CURVE.concat()),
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
            // Numbered parts, all but the last marked.
            let mut parts = self.parts.borrow_mut();
            assert_eq!(p[1] >> 1, parts.1);
            parts.0.extend(payload);
            parts.1 += 1;
            if p[1] & 1 > 0 {
                assert_eq!(p[0], 61);
                return true;
            }
            let (payload, _) = &std::mem::take(&mut *parts);
            // Something else it says on its own.
            self.answer(&[7, 0x20, 1]);
            if *payload == [0, 1, 0, 3] {
                self.answer(&[0, 1, 5, 0, 0]);
                return true;
            }
            assert_eq!(payload[..2], [5, 0x11]);
            let length = u16::from_be_bytes([payload[2], payload[3]]);
            assert_eq!(length as usize, payload.len() - 4);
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
                    0x0636 if self.prefix.len() == 1 => vec![17, 0, 0],
                    _ => vec![0, 0, 0],
                },
                (10, 1) => vec![62, 0, 1],
                (11, 1) => [1, 1, 0xff, 7][..self.sidetone].into(),
                (12, 1) => vec![25, 3, 4],
                (13 | 14, 1) => vec![1],
                (17, 0x11) => {
                    let bands = self.bands.borrow();
                    [&[args[0], bands.len() as u8 / 4], &bands[..]].concat()
                }
                _ => {
                    if (feature, function, args[0]) == (17, 0x21, 0) {
                        *self.bands.borrow_mut() = args[2..22].into();
                    }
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
    fn the_g_pro_x2_gets_a_worked_out_equalizer() {
        let fake = Fake::new(&[0x51]);
        let h = Centurion::meet(&fake, Audio::GProX2).unwrap();
        // It says which bands it has.
        let mut c = Audio::GProX2.control(Setting::Eq);
        assert_eq!(c.bands, [80, 240, 750, 2200, 6600]);
        assert_eq!(
            (c.options[..2].to_vec(), c.options.len()),
            (vec![-24, -22], 25)
        );
        h.read(&mut c);
        assert_eq!(c.value, [0, 0, 0, -6, 0]);
        fake.bands.borrow_mut()[1] = 100;
        h.read(&mut c);
        assert_eq!(c.bands[0], 100);
        fake.bands.borrow_mut()[1] = 80;
        fake.written.take();

        assert!(h.set(Setting::Eq, &[8, -4, 0, 0, 24]));
        let written = fake.written.take();
        // Now, and for after it was turned off.
        assert_eq!(written.len(), 2);
        assert_eq!(
            (written[0].0, written[0].1, written[1].2[0]),
            (17, 0x21, 0x80)
        );
        assert_eq!(written[0].2[1..], written[1].2[1..]);
        // The same as github.com/pwr-Solaar/Solaar works out for this curve.
        let hex: String = written[0].2.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hex, SOLAAR);

        // With other bands than known nothing is written.
        for bands in [CURVE[..4].concat(), [[0; 4]; 5].concat()] {
            *fake.bands.borrow_mut() = bands;
            assert!(!h.set(Setting::Eq, &[0; 5]));
        }
        assert!(fake.written.take().is_empty());
    }
    const SOLAAR: &str = "00050050040100f0fe0102ee00010898000119c80c01055ae300030e0002000000010035000500fe4800c57cb7009d0a48000889800081f07e00908f4800377ab8003c8e46006247820051917b0024d148009ceaba00e0034200c79186004d0a74003ad148009cdcc200aab5360079889400452a6000a7906b002246d800fac30e00c12dba0004065700b1070700f90200350005008a50006c0fb100506a4d00e6a38100b8d87c007f234f00c261b400f9c44800e2f58600622973007ff64f00e52dbd0075b13b00ae0995005c8d5f0091f64f00e55fda0084e82300b4c5c3002b7a3900de906b0022493c0085d92100978060009e5c62008567060020";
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
