//! Batteries of mice and headsets that only have lights and battery in this app.
use super::*;
use crate::headset_frames::check;

/// The answers to each step, or as many as came. `fits` tells them from what the device sends on its
/// own.
pub fn ask(dev: &HidDevice, steps: &[Packet], fits: impl Fn(&[u8], &[u8]) -> bool) -> Vec<Vec<u8>> {
    let mut answers = vec![];
    let mut silent = false;
    for step in steps {
        let answer = match step {
            Packet::Pause(ms) => {
                thread::sleep(Duration::from_millis(*ms));
                continue;
            }
            Packet::Tell(p) => {
                // One that didn't get it won't answer the next question.
                let _ = dev.write(p);
                continue;
            }
            Packet::Wake(report) => {
                input_report(dev, *report);
                continue;
            }
            // What follows may still have to end what was begun.
            _ if silent => continue,
            Packet::Poll(p, report) => dev.write(p).ok().and_then(|_| {
                // Fetching can itself take seconds from one that is off.
                let end = Instant::now() + Duration::from_millis(1500);
                loop {
                    thread::sleep(Duration::from_millis(50));
                    let answer = input_report(dev, *report).filter(|b| fits(p, b));
                    if answer.is_some() || Instant::now() > end {
                        break answer;
                    }
                }
            }),
            Packet::Feature(p) => (0..3).find_map(|_| {
                dev.send_feature_report(p).ok()?;
                thread::sleep(Duration::from_millis(60));
                let mut b = vec![0; p.len()];
                let n = dev.get_feature_report(&mut b).ok()?;
                b.truncate(n);
                // 1 is "busy"; and another program may have asked something else meanwhile.
                (n > 9 && b[1] != 1 && b[7..9] == p[7..9]).then_some(b)
            }),
            Packet::Write(p) => {
                let mut b = [0; 128];
                // What it sent earlier isn't the answer.
                while dev.read_timeout(&mut b, 0).is_ok_and(|n| n > 0) {}
                let sent = dev.write(p).is_ok();
                let mut tries = 0..if sent { 5 } else { 0 };
                tries.find_map(|_| {
                    let n = dev.read_timeout(&mut b, 300).ok()?;
                    (n > 0 && fits(p, &b[..n])).then(|| b[..n].to_vec())
                })
            }
        };
        silent = answer.is_none();
        answers.extend(answer);
    }
    answers
}
fn reading(level: Option<Level>) -> Reading {
    match level.filter(|l| l.0 <= 100) {
        Some((percent, cable)) => Reading {
            present: true,
            percent: Some(percent),
            cable: Some(cable),
            status: "Battery level received".into(),
            updated: now(),
            ..Default::default()
        },
        None => status(
            true,
            "Connected, but it isn't answering. It may be asleep or off.",
        ),
    }
}
/// A plugged in device of a list that has no page of its own, and its battery. A mouse on its cable
/// shows up next to its receiver, so all are asked until one answers.
pub fn battery_read(
    list: &'static [Device],
    api: &HidApi,
    processes: &[String],
) -> Option<(Model, Reading)> {
    let mut first = None;
    for d in hardware::plugged_all(list, false, api) {
        let reading = read_one(d, api, processes);
        let answered = reading.percent.is_some();
        if answered || first.is_none() {
            first = Some((d.model(), reading));
        }
        if answered {
            break;
        }
    }
    first
}
fn read_one(d: &Device, api: &HidApi, processes: &[String]) -> Reading {
    let mut controls = controls(d);
    // Only shown if Windows has it, which doesn't need the headset to be on.
    controls.retain_mut(|c| {
        if !d.audio.is_some_and(|a| a.by_sound_card(c.id)) {
            return true;
        }
        c.value = card_voice(&d.usb, None).into_iter().collect();
        !c.value.is_empty()
    });
    let reading = read_level(d, api, processes);
    // One that is off doesn't answer these questions either.
    if reading.paused.is_none() && (reading.percent.is_some() || d.battery.is_none()) {
        read_controls(d, api, &mut controls);
    }
    Reading {
        controls,
        ..reading
    }
}
fn read_level(d: &Device, api: &HidApi, processes: &[String]) -> Reading {
    if let Some(app) = maker_app(&d.brand, processes) {
        return Reading {
            paused: Some(app),
            ..status(
                true,
                &format!("{app} is running, so the app leaves this device alone"),
            )
        };
    }
    let Some(battery) = d.battery else {
        return status(true, "Connected. No battery to read.");
    };
    if battery == Battery::SharkV3 {
        return status(
            true,
            "Connected. It tells its battery level when that changes.",
        );
    }
    if battery == Battery::KrakenV3Pro {
        return reading(kraken(d).and_then(|h| h.battery()));
    }
    if battery == Battery::Centurion {
        return reading(centurion(d, api).and_then(|h| h.battery()));
    }
    let q = battery.question();
    let places = q.place.map(|p| [p]);
    let level = open_place(api, &d.usb, places.as_ref().map(|p| &p[..])).and_then(|dev| {
        let answers = ask(&dev, &q.steps, q.fits);
        (q.read)(&answers.iter().map(Vec::as_slice).collect::<Vec<_>>())
    });
    reading(level)
}
/// The batteries of Logitech devices, which need no list.
pub fn logitech_batteries(api: &HidApi) -> Vec<(Kind, Model, Reading)> {
    let read = |d: Logitech| {
        let level = d.battery();
        let model = Model {
            brand: "Logitech".into(),
            name: d.name.clone(),
            battery: level.is_some(),
            tunes: d.kind == Kind::Mouse,
            ..Default::default()
        };
        let reading = match level {
            None => status(true, "Connected. No battery to read."),
            level => reading(level),
        };
        let controls = if d.kind == Kind::Headset {
            d.controls()
        } else {
            vec![]
        };
        (
            d.kind,
            model,
            Reading {
                controls,
                ..reading
            },
        )
    };
    logitech(api, true).into_iter().map(read).collect()
}
/// Hears what a BlackShark V3 says about its battery on its own. Asking it can cut its link.
#[derive(Default)]
pub struct Listener {
    dev: Option<HidDevice>,
    name: String,
    percent: Option<u8>,
    cable: Option<bool>,
    updated: u64,
}
impl Listener {
    /// Starts or stops listening as the headset's receiver comes and goes.
    pub fn follow(&mut self, api: &HidApi) {
        let all = hardware::plugged_all(&HEADSETS, false, api);
        let found = all.iter().find(|d| d.battery == Some(Battery::SharkV3));
        match (found, &self.dev) {
            (None, _) => *self = Self::default(),
            (Some(d), None) => {
                self.name = d.name.clone();
                self.dev = d
                    .audio
                    .and_then(|a| open_place(api, &d.usb, Some(&[a.place()])));
            }
            _ => {}
        }
    }
    /// Takes in what it said since the last time.
    pub fn listen(&mut self) {
        let mut b = [0; 64];
        while let Some(read) = self.dev.as_ref().map(|d| d.read_timeout(&mut b, 0)) {
            match read {
                Ok(0) => break,
                Ok(n) => self.hear(&b[..n], now()),
                Err(_) => *self = Self::default(),
            }
        }
    }
    fn hear(&mut self, r: &[u8], now: u64) {
        // 2 if it says so by itself, 1 if a program asked.
        let whole = r.len() == 64 && r[0] == 2 && matches!(r[11], 1 | 2) && check(r) == r[62];
        match (whole.then(|| r[10]), r.get(13)) {
            (Some(0x21), Some(&level @ 0..=100)) => self.percent = Some(level),
            (Some(0x2a), Some(&cable @ 0..=1)) => self.cable = Some(cable == 1),
            // The link is new, so what it said before may be old.
            (Some(0x20), _) => {
                (self.percent, self.cable, self.updated) = (None, None, 0);
                return;
            }
            _ => return,
        }
        self.updated = now;
    }
    /// Puts it on the headset's page, if that's the one.
    pub fn fill(&self, shown: Option<&Model>, reading: &mut Reading) {
        let here = shown.is_some_and(|m| m.name == self.name) && reading.paused.is_none();
        if here && reading.present && self.percent.is_some() {
            reading.percent = self.percent;
            reading.cable = self.cable;
            reading.updated = self.updated;
            reading.status = "Battery level received".into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::peripherals::padded;
    #[test]
    fn a_blackshark_v3_says_its_level_by_itself() {
        let says = |register, value| {
            let mut r = padded(
                &[2, 2, 0x60, 0, 0, 0, 5, 0, 0, 0x80, register, 2, 1, value],
                64,
            );
            r[62] = check(&r);
            r
        };
        let shark = Model {
            name: "BlackShark V3".into(),
            ..Default::default()
        };
        let mut l = Listener {
            name: "BlackShark V3".into(),
            ..Default::default()
        };
        let shown = |l: &Listener| {
            let mut r = status(true, "Connected");
            l.fill(Some(&shark), &mut r);
            (r.percent, r.cable, r.updated)
        };
        assert_eq!(shown(&l), (None, None, 0));
        l.hear(&says(0x21, 84), 5);
        assert_eq!(shown(&l), (Some(84), None, 5));
        l.hear(&says(0x2a, 1), 6);
        assert_eq!(shown(&l), (Some(84), Some(true), 6));
        // Something else, too much, or damaged.
        l.hear(&says(0x55, 3), 7);
        l.hear(&says(0x21, 101), 7);
        let mut bad = says(0x21, 9);
        bad[13] = 8;
        l.hear(&bad, 7);
        l.hear(&[2, 2], 7);
        assert_eq!(shown(&l), (Some(84), Some(true), 6));
        // Not on another headset's page, nor while Razer's app runs.
        let mut r = status(true, "Connected");
        l.fill(Some(&Model::default()), &mut r);
        l.fill(None, &mut r);
        assert_eq!(r.percent, None);
        r.paused = Some("Razer software");
        l.fill(Some(&shark), &mut r);
        assert_eq!(r.percent, None);
        // What was known before the link broke may be old.
        l.hear(&says(0x20, 1), 8);
        assert_eq!(shown(&l), (None, None, 0));
    }
}
