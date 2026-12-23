//! Settings of headsets: noise cancelling, sidetone, equalizer and so on.
use super::*;
use crate::audio::{Audio, Control, Setting, CUSTOM};
use std::collections::HashMap;

/// What was last set on each headset, by its name, because most can't tell.
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Heard(HashMap<String, HashMap<Setting, Vec<i16>>>);
impl Heard {
    pub fn remember(&mut self, name: &str, s: Setting, value: &[i16]) {
        let of = self.0.entry(name.into()).or_default();
        of.insert(s, value.into());
    }
    /// Fills in what the headset didn't say.
    pub fn fill(&self, name: &str, controls: &mut [Control]) {
        let Some(set) = self.0.get(name) else { return };
        for c in controls.iter_mut().filter(|c| c.value.is_empty()) {
            if let Some(value) = set.get(&c.id).filter(|v| c.takes(v)) {
                c.value = value.clone();
            }
        }
    }
}
/// What a change leaves set: a curve of one's own also takes the place of the headset's sounds.
pub fn now_set(controls: &[Control], s: Setting, value: Vec<i16>) -> Vec<(Setting, Vec<i16>)> {
    let mut all = vec![(s, value)];
    let custom = |c: &Control| c.id == Setting::Preset && c.options.contains(&CUSTOM);
    if s == Setting::Eq && controls.iter().any(custom) {
        all.push((Setting::Preset, vec![CUSTOM]));
    }
    all
}
/// The settings a headset of the list has. Their values stay empty.
pub fn controls(d: &Device) -> Vec<Control> {
    let Some(audio) = d.audio else { return vec![] };
    d.can.iter().map(|&s| audio.control(s)).collect()
}
/// Asks it for their values.
pub fn read_controls(d: &Device, api: &HidApi, controls: &mut [Control]) {
    let Some(audio) = d.audio else { return };
    if let Some(h) = kraken(d) {
        for c in controls {
            c.value = h.value(c.id).into_iter().collect();
        }
        return;
    }
    if let Some(h) = centurion(d, api) {
        for c in controls {
            h.read(c);
        }
        return;
    }
    let questions = audio.questions();
    if questions.is_empty() {
        return;
    }
    let Some(dev) = open_place(api, &d.usb, Some(&[audio.place()])) else {
        return;
    };
    let answers = ask(&dev, &questions, |q, a| audio.fits(q, a));
    let asked = questions.iter().filter_map(|q| match q {
        Packet::Write(q) | Packet::Poll(q, _) => Some(q),
        _ => None,
    });
    for (s, value) in asked.zip(&answers).flat_map(|(q, a)| audio.known(q, a)) {
        if let Some(c) = controls.iter_mut().find(|c| c.id == s) {
            c.value = value;
        }
    }
}
/// Changes a setting of the headset that is shown.
pub fn set_headset(
    api: &HidApi,
    processes: &[String],
    shown: &Model,
    s: Setting,
    value: &[i16],
) -> Result<(), String> {
    if let Some(app) = maker_app(&shown.brand, processes) {
        return Err(format!("Close {app} first."));
    }
    let sent = |done: bool| {
        done.then_some(())
            .ok_or("The headset didn't take it. Turn it on and try again.".into())
    };
    let listed = hardware::plugged_all(&HEADSETS, false, api)
        .into_iter()
        .find(|d| d.brand == shown.brand && d.name == shown.name && d.can.contains(&s));
    if let Some((d, audio)) = listed.and_then(|d| Some((d, d.audio?))) {
        let first = audio.first(s);
        let packets = audio.set(s, value);
        let own = audio.centurion() || audio == Audio::KrakenV3Pro || audio.by_sound_card(s);
        let known = own || packets.is_some() || !first.is_empty();
        if !known || !audio.control(s).takes(value) {
            return Err("Unsupported headset setting.".into());
        }
        if audio.by_sound_card(s) {
            let now = card_voice(&d.usb, Some(value[0]));
            return sent(now == Some(value[0]));
        }
        if audio == Audio::KrakenV3Pro {
            return sent(kraken(d).is_some_and(|h| h.set(s, value[0])));
        }
        if audio.centurion() {
            return sent(centurion(d, api).is_some_and(|h| h.set(s, value)));
        }
        let Some(dev) = open_place(api, &d.usb, Some(&[audio.place()])) else {
            return sent(false);
        };
        let ask = |steps: &[Packet]| ask(&dev, steps, |q, a| audio.fits(q, a));
        let packets = match packets {
            None => {
                let now = ask(&first);
                if let Some(why) = audio.refuses(s, &now) {
                    return Err(why.into());
                }
                audio.change(s, value, &now)
            }
            packets => packets,
        };
        return sent(packets.is_some_and(|packets| {
            if !audio.confirms(s) {
                return send(&dev, &packets);
            }
            let asks = |p: &&Packet| matches!(p, Packet::Write(_) | Packet::Poll(..));
            let answers = ask(&packets);
            answers.len() == packets.iter().filter(asks).count() && audio.took(value, &answers)
        }));
    }
    if shown.brand == "Logitech" {
        let found = logitech(api, false);
        let mut found = found.iter().filter(|d| d.name == shown.name);
        return sent(found.any(|d| d.set(s, value)));
    }
    Err("The headset isn't available.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn own_curve_replaces_the_headsets_sound() {
        let has = [Setting::Preset, Setting::Eq].map(|s| Audio::Barracuda.control(s));
        let curve = vec![2; 10];
        assert_eq!(
            now_set(&has, Setting::Eq, curve.clone()),
            [(Setting::Eq, curve.clone()), (Setting::Preset, vec![255])]
        );
        assert_eq!(now_set(&has[1..], Setting::Eq, curve).len(), 1);
        assert_eq!(now_set(&has, Setting::Preset, vec![7]).len(), 1);
    }
    #[test]
    fn what_was_set_fills_in_what_a_headset_does_not_say() {
        let can = [Setting::Off, Setting::Sidetone, Setting::Mic];
        let mut found: Vec<_> = can.map(|s| Audio::Nova5.control(s)).into();
        found[0].value = vec![30];
        let mut set = Heard::default();
        set.remember("Nova 5", Setting::Off, &[5]);
        set.remember("Nova 5", Setting::Sidetone, &[4]);
        // More than this one takes, from a damaged file.
        set.remember("Nova 5", Setting::Mic, &[99]);
        set.remember("Nova 7", Setting::Mic, &[2]);
        set.fill("Nova 5", &mut found);
        assert_eq!(found[0].value, [30]);
        assert_eq!(found[1].value, [4]);
        assert!(found[2].value.is_empty());
        // The file survives a round trip.
        let file = serde_json::to_vec(&set).unwrap();
        let again: Heard = serde_json::from_slice(&file).unwrap();
        found[1].value = vec![];
        again.fill("Nova 5", &mut found);
        assert_eq!(found[1].value, [4]);
    }
}
