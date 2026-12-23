//! Batteries of mice and headsets that only have lights and battery in this app.
use super::*;

/// The answers to each step, or as many as came.
fn ask(dev: &HidDevice, q: &Question) -> Vec<Vec<u8>> {
    let mut answers = vec![];
    for step in &q.steps {
        let answer = match step {
            Packet::Pause(ms) => {
                thread::sleep(Duration::from_millis(*ms));
                continue;
            }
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
                    (n > 0 && b[..n].starts_with(q.begins)).then(|| b[..n].to_vec())
                })
            }
        };
        let Some(answer) = answer else { break };
        answers.push(answer);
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
    let Some(battery) = d.battery else {
        return status(true, "Connected. No battery to read.");
    };
    if let Some(app) = maker_app(&d.brand, processes) {
        return Reading {
            paused: Some(app),
            ..status(
                true,
                &format!("{app} is running, so the battery isn't read"),
            )
        };
    }
    let q = battery.question();
    let places = q.place.map(|p| [p]);
    let level = open_place(api, &d.usb, places.as_ref().map(|p| &p[..])).and_then(|dev| {
        let answers = ask(&dev, &q);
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
        (d.kind, model, reading)
    };
    logitech(api, true).into_iter().map(read).collect()
}
