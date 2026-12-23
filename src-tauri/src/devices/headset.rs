//! Razer Barracuda headsets: battery and settings.
use super::*;
use crate::audio::{self, Control, Setting};

pub fn headset_collection(d: &DeviceInfo) -> bool {
    HEADSETS.iter().any(|h| h.full && h.usb[0].is(d))
        && d.interface_number() == 3
        && d.usage_page() == 0xff00
        && [0, 1].contains(&d.usage())
}
pub struct Headset {
    dev: HidDevice,
    frames: Stream,
    seq: u8,
    pub reading: Reading,
    /// Its settings, with the values it has told so far.
    pub controls: Vec<Control>,
}
impl Headset {
    pub fn open(api: &HidApi) -> Option<Self> {
        let candidates: Vec<_> = api
            .device_list()
            .filter(|d| {
                headset_collection(d)
                    && caps(d).is_some_and(|c| {
                        c.InputReportByteLength == 64 && c.OutputReportByteLength == 64
                    })
            })
            .collect();
        if candidates.len() != 1 {
            return None;
        }
        let dev = candidates[0].open_device(api).ok()?;
        Some(Self {
            dev,
            frames: Stream::default(),
            seq: 0,
            reading: status(true, "Receiver present • waiting for telemetry"),
            controls: HEADSETS.iter().find(|h| h.full).map_or(vec![], controls),
        })
    }
    pub fn consider(&mut self, f: &[u8]) {
        if let Some(on) = link(f) {
            if !on {
                self.reading = status(true, "Receiver present • headset link down")
            } else {
                self.reading.status = "Wireless link reported online".into()
            }
        }
        if let Some(p) = telemetry(f, 0x21, 2).filter(|&p| p <= 100) {
            self.reading.percent = Some(p);
            self.reading.updated = now();
            self.reading.status = "Passive battery report".into()
        }
        if let Some(b) = telemetry(f, 0x2a, 2).filter(|&b| b <= 1) {
            self.reading.cable = Some(b == 1);
        }
    }
    pub fn read(&mut self, ms: i32) -> Result<Vec<Vec<u8>>, ()> {
        let mut b = [0; 64];
        let n = self.dev.read_timeout(&mut b, ms).map_err(|_| ())?;
        Ok(self.frames.feed(&b[..n]))
    }
    pub fn passive(&mut self) -> bool {
        for _ in 0..4 {
            match self.read(0) {
                Ok(frames) => {
                    if frames.is_empty() {
                        break;
                    }
                    for f in frames {
                        self.consider(&f);
                    }
                }
                Err(_) => return false,
            }
        }
        true
    }
    pub fn exchange(
        &mut self,
        group: u8,
        body: &[u8],
        ms: u64,
        accept: impl Fn(&[u8], u8) -> bool,
    ) -> Option<Vec<u8>> {
        self.seq = self.seq % 127 + 1;
        let seq = self.seq;
        let p = razer_frame(seq, group, body);
        self.dev.write(&p).ok()?; // byte count is 0 on synchronous completion; see keyboard_send
        let deadline = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < deadline {
            let left = deadline
                .saturating_duration_since(Instant::now())
                .as_millis()
                .min(100) as i32;
            let frames = self.read(left.max(1)).ok()?;
            for f in frames {
                self.consider(&f);
                if accept(&f, seq) {
                    return Some(f);
                }
            }
        }
        None
    }
    pub fn route(&mut self, on: bool) -> bool {
        self.exchange(0x0e, &[2, 0xe1, on as u8], 800, |f, s| {
            f.len() >= 13 && f[10] == 0x0e && f[11] == (0x80 | s) && f[12] == 0
        })
        .is_some()
    }
    /// Runs `f` with commands routed to the headset. Requires a handshake, a reported online
    /// link and the local route first, and always attempts to restore the route.
    pub fn routed<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> Result<T, &'static str> {
        const NO_REPLY: &str = "The receiver didn't answer. Nothing was changed.";
        let mut handshake = [0u8; 64];
        handshake[..2].copy_from_slice(&[1, 0x40]);
        if self.dev.write(&handshake).is_err() {
            return Err(NO_REPLY);
        }
        let mut reply = [0u8; 64];
        let end = Instant::now() + Duration::from_millis(500);
        let mut ok = false;
        while Instant::now() < end {
            match self.dev.read_timeout(&mut reply, 80) {
                Ok(n) if n >= 4 && reply[..4] == [1, 0x40, 1, 1] => {
                    ok = true;
                    break;
                }
                Ok(n) => {
                    for f in self.frames.feed(&reply[..n]) {
                        self.consider(&f)
                    }
                }
                Err(_) => return Err(NO_REPLY),
            }
        }
        if !ok {
            return Err(NO_REPLY);
        }
        let online = self
            .exchange(0x0e, &[1, 0xe3], 900, |f, _| {
                f.len() == 12 && f[10] == 0xe3 && f[11] <= 1
            })
            .and_then(|f| link(&f));
        if online != Some(true) {
            return Err("The headset is off or out of range. Turn it on and try again.");
        }
        let local = self
            .exchange(0x0e, &[1, 0xe0], 900, |f, _| {
                f.len() == 12 && f[10] == 0xe0 && f[11] <= 1
            })
            .map(|f| f[11] == 0);
        if local != Some(true) {
            return Err(NO_REPLY);
        }
        let out = self.route(true).then(|| f(self));
        if !self.route(false) {
            self.reading.status = "Route restore not confirmed • disable active queries".into();
            return Err("The receiver didn't confirm its normal mode. If audio stops, replug it.");
        }
        out.ok_or(NO_REPLY)
    }
    /// Reads one of the headset's registers.
    fn ask(&mut self, register: u8) -> Option<Vec<u8>> {
        let answers = |f: &[u8], _| field(f, register, 1).is_some();
        let f = self.exchange(8, &barracuda_read(register), 1200, answers)?;
        field(&f, register, 1).map(<[u8]>::to_vec)
    }
    /// Asks for a setting's value and keeps it.
    fn learn(&mut self, s: Setting) -> Option<Vec<i16>> {
        let data = self.ask(audio::barracuda_register(s)?)?;
        let c = self.controls.iter_mut().find(|c| c.id == s)?;
        c.value = audio::barracuda_value(s, &data);
        Some(c.value.clone())
    }
    /// Changes a setting and reads it back.
    pub fn set(&mut self, s: Setting, value: &[i16]) -> Result<(), String> {
        let takes = |c: &Control| c.id == s && c.takes(value);
        let writes = audio::barracuda(s, value).filter(|_| self.controls.iter().any(takes));
        let writes = writes.ok_or("Unsupported headset setting.")?;
        let kept = self.routed(|h| {
            for (register, data) in &writes {
                let set = register | 0x80;
                let answers = |f: &[u8], _| field(f, set, 1).is_some();
                h.exchange(8, &barracuda_write(*register, data), 1200, answers);
            }
            if s == Setting::Eq {
                h.learn(Setting::Preset);
            }
            h.learn(s)
        })?;
        match kept {
            Some(kept) if kept == value => Ok(()),
            Some(_) => Err("The headset kept its old setting.".into()),
            None => Err("Sent, but the headset didn't confirm it.".into()),
        }
    }
    pub fn query(&mut self) {
        let Ok((Some(p), c)) = self.routed(|h| {
            let one = |data: Vec<u8>| (data.len() == 1).then(|| data[0]);
            let p = h.ask(0x21).and_then(one).filter(|&p| p <= 100);
            let c = p
                .and_then(|_| h.ask(0x2a).and_then(one))
                .filter(|&x| x <= 1)
                .map(|x| x == 1);
            // Its settings too, once.
            for i in 0..if p.is_some() { h.controls.len() } else { 0 } {
                if h.controls[i].value.is_empty() {
                    h.learn(h.controls[i].id);
                }
            }
            (p, c)
        }) else {
            return;
        };
        self.reading = Reading {
            present: true,
            percent: Some(p),
            cable: c,
            status: "Active battery response (experimental)".into(),
            updated: now(),
            ..Default::default()
        };
    }
}
