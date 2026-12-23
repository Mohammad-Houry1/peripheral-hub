//! Batteries of mice and headsets that only have lights and battery in this app.
use super::*;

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
