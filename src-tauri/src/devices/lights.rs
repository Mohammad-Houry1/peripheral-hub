//! Lights of keyboards, mice, headsets, fans and other devices the app has no page of settings for.
use super::*;
use crate::{
    gear::{via_own, via_questions, Gear},
    gpu::Steady,
};

/// One of those devices, for the dashboard.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct DeviceLight {
    /// Brand and model. Looks are saved under it.
    pub name: String,
    pub leds: usize,
    pub status: String,
}
enum How {
    /// Mode: see Lamp::paint.
    Listed(HidDevice, Lamp, u8),
    Logitech(Logitech, Glow),
    /// It only plays its own effects.
    Refused,
}
struct Lit {
    brand: String,
    name: String,
    /// Tells two of the same model apart.
    unit: String,
    how: How,
    /// Gives a listed one its own lighting back.
    stop: Vec<Packet>,
    leds: Vec<f64>,
    shown: Vec<[u8; 3]>,
    at: Instant,
    steady: Steady,
}
pub fn send(dev: &HidDevice, packets: &[Packet]) -> bool {
    let sent = packets.iter().all(|p| match p {
        Packet::Write(p) | Packet::Tell(p) => dev.write(p).is_ok(),
        Packet::Poll(p, answer) => {
            let done = dev.write(p).is_ok();
            // It needs a moment, and waits for its answer to be fetched.
            thread::sleep(Duration::from_millis(100));
            input_report(dev, *answer);
            done
        }
        Packet::Wake(report) => {
            input_report(dev, *report);
            true
        }
        Packet::Feature(p) => dev.send_feature_report(p).is_ok(),
        Packet::Pause(ms) => {
            thread::sleep(Duration::from_millis(*ms));
            true
        }
    });
    drain(dev);
    sent
}
/// Answers pile up otherwise. At most a few, so a chatty device can't hold up the others.
fn drain(dev: &HidDevice) {
    let mut b = [0; 1025];
    for _ in 0..16 {
        if !dev.read_timeout(&mut b, 0).is_ok_and(|n| n > 0) {
            break;
        }
    }
}
/// Whether an Apex keyboard's version text is 1.19.7 or later.
fn new_firmware(text: &[u8]) -> bool {
    let text = String::from_utf8_lossy(text);
    let mut parts = text
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .filter(|p| p.matches('.').count() >= 2);
    let Some(version) = parts.next() else {
        return false;
    };
    let numbers: Vec<u32> = version.split('.').filter_map(|n| n.parse().ok()).collect();
    numbers >= vec![1, 19, 7]
}
impl Lit {
    fn start(d: &Device, mut lamp: Lamp, (unit, dev): (String, HidDevice)) -> Option<Self> {
        let ask = |question: &Packet| {
            drain(&dev);
            let Packet::Write(p) = question else {
                return vec![];
            };
            let mut b = [0; 1025];
            let sent = dev.write(p).is_ok();
            let n = if sent {
                dev.read_timeout(&mut b, 200).unwrap_or(0)
            } else {
                0
            };
            b[..n].to_vec()
        };
        let mut mode = 1;
        match lamp {
            Lamp::Corsair {
                kind: Corsair::Fixed,
                ..
            } => mode = 0x22,
            Lamp::Corsair {
                kind: Corsair::Old | Corsair::New,
                ..
            } => {
                let [question, done] = lamp.corsair_question();
                if ask(&question).get(2) == Some(&0) {
                    mode = 0x22;
                }
                ask(&done);
            }
            Lamp::Apex {
                start: Start::NewFirmware,
                ..
            } => {
                let mut question = vec![0; 65];
                question[1] = 0x90;
                if new_firmware(&ask(&Packet::Write(question))) {
                    lamp = lamp.newer();
                }
            }
            _ if lamp.with_layout(0).is_some() => {
                let (question, at) = Lamp::LAYOUT_QUESTION;
                let mut p = vec![0; 65];
                p[..3].copy_from_slice(&question);
                let layout = ask(&Packet::Write(p)).get(at).copied();
                lamp = lamp.with_layout(layout.unwrap_or(0)).unwrap_or(lamp);
            }
            _ => {}
        }
        let mut stop = lamp.stop();
        let mut refused = false;
        if lamp == Lamp::Royuan {
            let (live, back) = royuan::take(&dev, &unit)?;
            refused = !live;
            stop = vec![back];
        }
        if let Lamp::Gear(gear) = lamp {
            if gear == Gear::Via {
                let answers = via_questions().map(|q| ask(&q));
                if answers.iter().any(Vec::is_empty) {
                    return None;
                }
                let own = via_own(&answers);
                refused = own.is_none();
                stop = own.unwrap_or_default();
            }
            if let Some(firmware) = gear.firmware() {
                let product = dev.get_product_string().ok().flatten()?;
                refused = !product.trim().ends_with(firmware);
            }
        }
        (refused || send(&dev, &lamp.start())).then(|| Self {
            brand: d.brand.clone(),
            name: format!("{} {}", d.brand, d.name),
            unit,
            leds: lamp.leds(),
            how: if refused {
                How::Refused
            } else {
                How::Listed(dev, lamp, mode)
            },
            stop,
            shown: vec![],
            at: Instant::now(),
            steady: Steady::default(),
        })
    }
    /// Shows the colors for t seconds in, if they changed or the device would forget them.
    /// False if it's gone.
    fn show(&mut self, c: &Config, t: f64) -> bool {
        let look = c.device_looks.get(&self.name).cloned().unwrap_or_default();
        if let How::Listed(dev, Lamp::Gear(gear), _) = &self.how {
            let play = zone_play(c, &look);
            if let Some(packets) = gear.play(&play) {
                return !self.steady.due(play, Instant::now()) || send(dev, &packets);
            }
        }
        let colors = led_colors(c, &look, t, &self.leds);
        let keep = match &self.how {
            How::Listed(_, lamp, _) => lamp.keep(),
            How::Logitech(..) => 20_000,
            How::Refused => return true,
        };
        let old = self.at.elapsed() >= Duration::from_millis(keep);
        if self.shown == colors && !old {
            return true;
        }
        let sent = match &self.how {
            How::Listed(dev, lamp, mode) => send(dev, &lamp.paint(*mode, &colors)),
            How::Logitech(d, glow) => {
                let before = if old { &[][..] } else { &self.shown };
                d.paint(glow, before, &colors)
            }
            How::Refused => true,
        };
        self.shown = colors;
        self.at = Instant::now();
        sent
    }
    fn release(&self) {
        match &self.how {
            How::Listed(dev, ..) => {
                send(dev, &self.stop);
            }
            How::Logitech(d, _) => d.release(),
            How::Refused => {}
        }
    }
}
fn is_slow(d: &Device) -> bool {
    matches!(d.light, Some(Lamp::Gear(gear)) if gear.slow())
}
/// The listed devices with lights that are plugged in, either the slow or the other ones. Several
/// entries can stand for one model.
fn found(api: &HidApi, slow: bool) -> Vec<&'static Device> {
    let mut list: Vec<&Device> = vec![];
    let boards = royuan::boards(api);
    for d in hardware::devices().filter(|d| is_slow(d) == slow) {
        let twice = |x: &&Device| (&x.brand, &x.name) == (&d.brand, &d.name);
        if !d.full && d.light.is_some() && d.here(api, &boards) && !list.iter().any(twice) {
            list.push(d);
        }
    }
    list
}
/// Drives these lights until `rx` closes. On its own thread: some devices take their time. The ones
/// that always do, like fan hubs, have a second one.
pub fn device_lights(
    slow: bool,
    mut c: Config,
    rx: Receiver<Command>,
    started: Instant,
    status: &Mutex<[Vec<DeviceLight>; 2]>,
) {
    let mut api: Option<HidApi> = None;
    let mut open: Vec<Lit> = vec![];
    let mut here: Vec<&Device> = vec![];
    let mut processes = vec![];
    let mut logitechs = 0;
    let (mut next_scan, mut next_proc) = (Instant::now(), Instant::now());
    let mut next_logitech = Instant::now();
    loop {
        let now = Instant::now();
        if now >= next_proc && c.devices_rgb {
            processes = process_names();
            next_proc = now + Duration::from_secs(5);
        }
        let rival = rgb_app(&processes);
        let busy = |brand: &str| rival.or_else(|| maker_app(brand, &processes));
        open.retain(|l| {
            let keep = c.devices_rgb && busy(&l.brand).is_none();
            // Another program has them now, so only a switch-off gives them back.
            if !c.devices_rgb {
                l.release();
            }
            keep
        });
        if now >= next_scan {
            if let Some(a) = refreshed(&mut api) {
                here = found(a, slow);
                let plugged = |l: &Lit| {
                    here.iter()
                        .any(|d| l.name == format!("{} {}", d.brand, d.name))
                };
                open.retain(|l| !matches!(l.how, How::Refused) || plugged(l));
                if c.devices_rgb {
                    for d in &here {
                        let Some(lamp) = d.light.filter(|_| busy(&d.brand).is_none()) else {
                            continue;
                        };
                        let name = format!("{} {}", d.brand, d.name);
                        let same = open.iter().filter(|l| l.name == name);
                        let have: Vec<_> = same.map(|l| l.unit.clone()).collect();
                        let new = if lamp == Lamp::Royuan {
                            royuan::open(a, d, &have)
                        } else {
                            open_units(a, &d.usb, lamp.place(), &have)
                        };
                        open.extend(new.into_iter().filter_map(|dev| Lit::start(d, lamp, dev)));
                    }
                }
                // Asking takes a while when one sleeps, so not at every scan.
                let count = if slow { 0 } else { logitech_count(a) };
                let due = count != logitechs || now >= next_logitech;
                if !slow && c.devices_rgb && due && busy("Logitech").is_none() {
                    logitechs = count;
                    next_logitech = now + Duration::from_secs(60);
                    for d in logitech(a, false) {
                        let name = format!("Logitech {}", d.name);
                        if open.iter().any(|l| l.unit == d.unit) {
                            continue;
                        }
                        if let Some(glow) = d.lights() {
                            open.push(Lit {
                                brand: "Logitech".into(),
                                name,
                                unit: d.unit.clone(),
                                leds: glow.leds(),
                                how: How::Logitech(d, glow),
                                stop: vec![],
                                shown: vec![],
                                at: Instant::now(),
                                steady: Steady::default(),
                            });
                        }
                    }
                }
            }
            next_scan = now + Duration::from_secs(c.interval);
        }
        let t = started.elapsed().as_secs_f64();
        // One that fails is opened again at the next scan.
        open.retain_mut(|l| l.show(&c, t));

        let mut list: Vec<DeviceLight> = here
            .iter()
            .map(|d| DeviceLight {
                name: format!("{} {}", d.brand, d.name),
                leds: d.light.map_or(0, |l| l.leds().len()),
                status: match busy(&d.brand) {
                    _ if !c.devices_rgb => "Off".into(),
                    Some(app) => format!("Paused: {app} is running"),
                    None => "Not answering, retrying at the next scan".into(),
                },
            })
            .collect();
        for l in &open {
            list.retain(|d| d.name != l.name);
            list.push(DeviceLight {
                name: l.name.clone(),
                leds: l.leds.len(),
                status: match l.how {
                    How::Refused => "This one can't show the app's colors".into(),
                    How::Listed(_, Lamp::Gear(Gear::Evision | Gear::RedragonMouse), _) => {
                        "On. It keeps each look in its own memory, so changes take 2 seconds".into()
                    }
                    _ => light_status(true, true, None, control_center(&l.brand, &processes)),
                },
            });
        }
        list.sort_by(|a, b| a.name.cmp(&b.name));
        status.lock().unwrap_or_else(|e| e.into_inner())[slow as usize] = list;

        let moves = |l: &Lit| {
            let look = c.device_looks.get(&l.name).cloned().unwrap_or_default();
            leds_move(&c, &look) && !matches!(l.how, How::Refused)
        };
        let wait = if open.iter().any(moves) {
            Duration::from_millis(50)
        } else if !open.is_empty() {
            Duration::from_millis(400)
        } else {
            next_scan.saturating_duration_since(Instant::now())
        };
        match rx.recv_timeout(wait) {
            Ok(Command::Refresh) => {
                next_scan = Instant::now();
                next_logitech = Instant::now();
            }
            Ok(Command::Settings(new)) => {
                if new.devices_rgb != c.devices_rgb {
                    (next_scan, next_proc) = (Instant::now(), Instant::now());
                    next_logitech = Instant::now();
                }
                c = new;
            }
            Ok(_) | Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                open.iter().for_each(Lit::release);
                return;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn apex_firmware() {
        assert!(new_firmware(b"\x901.19.7\0\0"));
        assert!(new_firmware(b"KBD 2.0.1"));
        assert!(!new_firmware(b"1.19.6"));
        assert!(!new_firmware(b"1.2.10"));
        assert!(!new_firmware(b""));
    }
    #[test]
    fn makers_apps_are_noticed() {
        let app = |brand, process: &str| maker_app(brand, &[process.to_string()]);
        assert_eq!(app("Corsair", "icue.exe"), Some("Corsair iCUE"));
        assert_eq!(app("Razer", "icue.exe"), None);
        assert_eq!(app("Glorious", "icue.exe"), None);
    }
}
