//! Reads and changes DPI, polling rate, buttons and keys of the mouse or keyboard that is shown.
use super::*;
use crate::tuning::{Change, Tuner, Tuning, OFF, OTHER};
use std::collections::HashMap;

/// What was last set on devices that can't tell, and what the keys the app changed did before, each
/// by the device's name.
pub type Kept = HashMap<String, Change>;

/// Whether these are keys, not a mouse's buttons.
fn keys(t: &Tuning) -> bool {
    t.buttons.iter().any(|b| b.name.is_empty())
}
/// Adds what the device can't tell.
fn fill(t: &mut Tuning, kept: &Change) {
    if keys(t) {
        for (id, did) in &kept.buttons {
            for b in t.buttons.iter_mut().filter(|b| b.id == *id) {
                b.start = Some(*did);
            }
        }
        // Places without a key, and keys that do something only the keyboard knows.
        t.buttons
            .retain(|b| b.start.is_some() || !matches!(b.does, OFF | OTHER));
        for b in &mut t.buttons {
            b.start = b.start.or(Some(b.does));
        }
    } else if t.silent && t.allows(kept).is_ok() {
        t.put(kept);
    }
}
fn remember(kept: &mut Change, now: &Tuning, c: &Change) {
    if keys(now) {
        for (id, _) in &c.buttons {
            let key = now.buttons.iter().find(|b| b.id == *id);
            if let Some(start) = key.and_then(|b| b.start) {
                if kept.buttons.iter().all(|k| k.0 != *id) {
                    kept.buttons.push((*id, start));
                }
            }
        }
    } else if now.silent {
        if c.dpi.is_some() {
            kept.dpi = c.dpi.clone();
        }
        kept.knobs.retain(|k| c.knobs.iter().all(|n| n.0 != k.0));
        kept.knobs.extend(&c.knobs);
        kept.buttons
            .retain(|b| c.buttons.iter().all(|n| n.0 != b.0));
        kept.buttons.extend(&c.buttons);
    }
}
/// Sends a packet and gives back the answer, for a device of the list.
type Link = Box<dyn Fn(Packet) -> Option<Vec<u8>>>;
fn link(d: &Device, tuner: &Tuner, api: &HidApi) -> Option<Link> {
    if let Tuner::Royuan(_) = tuner {
        let (_, dev) = royuan::open(api, d, &[]).into_iter().next()?;
        return Some(Box::new(move |p| match p {
            Packet::Feature(p) if p[1] >= 0x80 => royuan::ask(&dev, p[1]),
            p => send(&dev, &[p, Packet::Pause(100)]).then(Vec::new),
        }));
    }
    // Razer's have none; see Lamp::place.
    let places = d.light.as_ref().and_then(Lamp::place);
    let dev = open_place(api, &d.usb, places)?;
    let via = matches!(tuner, Tuner::Via(_));
    let fits = move |q: &[u8], a: &[u8]| match q[1] {
        // The part of the keys that was asked for.
        5 | 0x12 if via => a.len() > 3 && a[..4] == q[1..5],
        _ if via => a.first() == Some(&q[1]),
        // ASUS: an answer to a question, or that it sleeps.
        0x12 => a.len() > 1 && (a[..2] == q[1..3] || a[..2] == [0xff, 0xaa]),
        _ => a.len() > 1,
    };
    Some(Box::new(move |p| match p {
        Packet::Tell(_) => send(&dev, &[p, Packet::Pause(50)]).then(Vec::new),
        p => ask(&dev, &[p], fits).pop(),
    }))
}
const SILENT: &str = "It isn't answering. Wake it or turn it on and try again.";
const PARTLY: &str = "Not everything was taken. This page shows what is set now.";
/// Changes what is asked, if anything, and tells what is set then.
pub fn tune(
    api: &HidApi,
    processes: &[String],
    shown: &Model,
    change: Option<&Change>,
    kept: &mut Kept,
) -> Result<Tuning, String> {
    if let Some(app) = maker_app(&shown.brand, processes) {
        return Err(format!("Close {app} first."));
    }
    let run = |read: &dyn Fn() -> Option<Tuning>,
               write: &dyn Fn(&Tuning, &Change) -> bool,
               kept: &mut Kept| {
        let kept = kept.entry(shown.name.clone()).or_default();
        let mut now = read()?;
        fill(&mut now, kept);
        let Some(c) = change else {
            return Some(Ok(now));
        };
        if let Err(why) = now.allows(c) {
            return Some(Err(why.to_string()));
        }
        if now.silent {
            if !write(&now, c) {
                return Some(Err(SILENT.into()));
            }
            remember(kept, &now, c);
            now.put(c);
            return Some(Ok(now));
        }
        // Also if it only takes a part of it: the first value of a key must not get lost.
        remember(kept, &now, c);
        let done = write(&now, c);
        // A new polling rate can make it plug itself in again.
        thread::sleep(Duration::from_millis(200));
        let Some(mut after) = read() else {
            now.put(c);
            return Some(done.then_some(now).ok_or(SILENT.into()));
        };
        fill(&mut after, kept);
        Some((done && after.has(c)).then_some(after).ok_or(PARTLY.into()))
    };
    let lists = [&*MICE, &*KEYBOARDS].map(|l| hardware::plugged_all(l, false, api));
    // A mouse on its cable shows up next to its receiver.
    for d in lists.into_iter().flatten() {
        let Some(tuner) = d.tune.as_ref() else {
            continue;
        };
        if (&d.brand, &d.name) != (&shown.brand, &shown.name) {
            continue;
        }
        let Some(link) = link(d, tuner, api) else {
            continue;
        };
        let read = || tuner.read(&*link);
        if let Some(result) = run(&read, &|now, c| tuner.write(now, c, &*link), kept) {
            return result;
        }
    }
    if shown.brand == "Logitech" {
        for d in logitech(api, true) {
            if d.kind == Kind::Mouse && d.name == shown.name {
                if let Some(result) = run(&|| d.tuning(), &|_, c| d.tune(c), kept) {
                    return result;
                }
            }
        }
    }
    Err(SILENT.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tuning::{Dial, KEY};

    fn device(name: &str, list: &'static [Device]) -> Tuning {
        let d = list.iter().find(|d| d.name == name).unwrap();
        d.tune.as_ref().unwrap().read(&|_| None).unwrap()
    }
    #[test]
    fn a_silent_mouse_shows_what_was_set_here() {
        let mut kept = Change::default();
        let mut now = device("Aerox 3", &MICE);
        let first = Change {
            dpi: Some((vec![800], 0)),
            knobs: vec![(Dial::Polling, 500)],
            buttons: vec![(4, OFF), (5, KEY | 4)],
        };
        remember(&mut kept, &now, &first);
        let second = Change {
            buttons: vec![(4, 4)],
            ..Default::default()
        };
        remember(&mut kept, &now, &second);
        fill(&mut now, &kept);
        assert_eq!(now.dpi.as_ref().unwrap().stages, [800]);
        assert_eq!(now.knobs[0].value, Some(500));
        assert_eq!((now.buttons[3].does, now.buttons[4].does), (4, KEY | 4));
        // A damaged file.
        kept.dpi = Some((vec![], 7));
        let mut now = device("Aerox 3", &MICE);
        fill(&mut now, &kept);
        assert_eq!(now, device("Aerox 3", &MICE));
    }
    #[test]
    fn a_changed_key_keeps_its_first_name() {
        let key = |id, does| crate::tuning::Button {
            id,
            name: String::new(),
            does,
            start: None,
        };
        let read = |caps| Tuning {
            buttons: vec![key(0, caps), key(1, OFF), key(2, OTHER)],
            ..Default::default()
        };
        let mut now = read(KEY | 0x39);
        let mut kept = Change::default();
        fill(&mut now, &kept);
        assert_eq!(now.buttons.len(), 1);
        assert_eq!(now.buttons[0].start, Some(KEY | 0x39));
        let set = |does| Change {
            buttons: vec![(0, does)],
            ..Default::default()
        };
        remember(&mut kept, &now, &set(OFF));
        let mut now = read(OFF);
        fill(&mut now, &kept);
        assert_eq!(
            (now.buttons[0].does, now.buttons[0].start),
            (OFF, Some(KEY | 0x39))
        );
        // Changing it again doesn't make that its first value.
        remember(&mut kept, &now, &set(KEY | 4));
        assert_eq!(kept.buttons, [(0, KEY | 0x39)]);
    }
    #[test]
    fn listed_settings_can_be_reached() {
        let mut found = 0;
        for d in hardware::devices().filter(|d| d.tune.is_some()) {
            found += 1;
            assert!(!d.full, "{}", d.name);
            let placed = d.light.as_ref().is_some_and(|l| l.place().is_some());
            let reached = match d.tune.as_ref().unwrap() {
                Tuner::Razer(_) => d.usb[0].0 == 0x1532,
                Tuner::Royuan(_) => !d.boards.is_empty(),
                _ => placed,
            };
            assert!(reached, "{} {}", d.brand, d.name);
        }
        assert!(found > 300);
    }
}
