//! The own voice of headsets whose USB sound card mixes it in, such as Corsair's HS80 RGB. Windows
//! shows such a card as a graph of parts, and lets programs turn each volume in it.
use super::*;
use windows::{
    core::{Interface, Result},
    Win32::{
        Media::{
            Audio::*,
            KernelStreaming::{KSNODETYPE_MUTE, KSNODETYPE_VOLUME},
        },
        System::Com::*,
    },
};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Volume,
    Mute,
    /// Where the PC's sound comes in.
    Stream,
    /// A microphone or a speaker.
    Jack,
    Other,
}
/// A part of a sound card, and the parts its sound comes from.
#[derive(Debug)]
struct Part {
    kind: Kind,
    from: Vec<usize>,
}
/// The volume of the microphone in the headset's sound, and its switch if it has one. The first part
/// is the speaker.
fn own_voice(parts: &[Part]) -> Option<(usize, Option<usize>)> {
    let before = |i: usize| {
        let mut all = vec![i];
        let mut next = 0;
        while let Some(&i) = all.get(next) {
            let new: Vec<_> = parts[i].from.iter().filter(|p| !all.contains(p)).collect();
            all.extend(new);
            next += 1;
        }
        all.into_iter().map(|i| &parts[i]).collect::<Vec<_>>()
    };
    let only = |kind| {
        let mut found = (0..parts.len()).filter(|&i| {
            let before = before(i);
            let microphone = |p: &&Part| p.kind == Kind::Jack && p.from.is_empty();
            parts[i].kind == kind
                && before.iter().any(microphone)
                && !before.iter().any(|p| p.kind == Kind::Stream)
        });
        found.next().filter(|_| found.next().is_none())
    };
    Some((only(Kind::Volume)?, only(Kind::Mute)))
}
/// How loud a level from 1 to 10 is, between the card's own ends.
fn decibels(level: i16, (least, most): (f32, f32)) -> f32 {
    least + (most - least) * level as f32 / 10.0
}
fn level(decibels: f32, (least, most): (f32, f32)) -> i16 {
    if most <= least {
        return 10;
    }
    let part = (decibels - least) / (most - least);
    ((part * 10.0).round() as i16).clamp(1, 10)
}
/// Whether Windows' name of a sound card is one of these devices.
fn is_card(name: &str, ids: &[hardware::Id]) -> bool {
    let name = name.to_lowercase();
    let mut ids = ids.iter();
    ids.any(|id| name.contains(&format!("usb#vid_{:04x}&pid_{:04x}", id.0, id.1)))
}
struct Voice {
    volume: IAudioVolumeLevel,
    mute: Option<IAudioMute>,
}
impl Voice {
    unsafe fn ends(&self) -> Result<(f32, f32)> {
        let (mut least, mut most, mut step) = (0.0, 0.0, 0.0);
        self.volume
            .GetLevelRange(0, &mut least, &mut most, &mut step)?;
        Ok((least, most))
    }
    unsafe fn read(&self) -> Result<i16> {
        let (now, ends) = (self.volume.GetLevel(0)?, self.ends()?);
        let off = match &self.mute {
            Some(mute) => mute.GetMute()?.as_bool(),
            None => now <= ends.0,
        };
        Ok(if off { 0 } else { level(now, ends) })
    }
    unsafe fn set(&self, value: i16) -> Result<()> {
        if value > 0 || self.mute.is_none() {
            let wanted = decibels(value, self.ends()?);
            for channel in 0..self.volume.GetChannelCount()? {
                self.volume.SetLevel(channel, wanted, None)?;
            }
        }
        match &self.mute {
            Some(mute) => mute.SetMute(value == 0, None),
            None => Ok(()),
        }
    }
}
/// Every part whose sound ends up in this one, which comes first.
unsafe fn walk(speaker: IPart) -> Result<(Vec<IPart>, Vec<Part>)> {
    let mut ids = vec![speaker.GetLocalId()?];
    let mut all = vec![speaker];
    let mut parts = vec![];
    while let Some(part) = all.get(parts.len()).cloned() {
        let mut from = vec![];
        // The last ones say there are none with an error.
        if let Ok(list) = part.EnumPartsIncoming() {
            for i in 0..list.GetCount()? {
                let next = list.GetPart(i)?;
                let id = next.GetLocalId()?;
                let at = ids.iter().position(|known| *known == id);
                from.push(at.unwrap_or(all.len()));
                if at.is_none() {
                    ids.push(id);
                    all.push(next);
                }
            }
        }
        let kind = if part.GetPartType()? == Connector {
            match part.cast::<IConnector>()?.GetType()? {
                ConnectorType::Physical_Internal | ConnectorType::Physical_External => Kind::Jack,
                _ => Kind::Stream,
            }
        } else {
            match part.GetSubType()? {
                KSNODETYPE_VOLUME => Kind::Volume,
                KSNODETYPE_MUTE => Kind::Mute,
                _ => Kind::Other,
            }
        };
        parts.push(Part { kind, from });
    }
    Ok((all, parts))
}
unsafe fn control<T: Interface>(part: &IPart) -> Option<T> {
    let mut found = std::ptr::null_mut();
    part.Activate(CLSCTX_ALL.0, &T::IID, Some(&mut found))
        .ok()?;
    (!found.is_null()).then(|| T::from_raw(found))
}
/// Goes through what plays sound, with the name of each one's card and its speaker, until one has
/// what is looked for.
unsafe fn outputs<T>(mut look: impl FnMut(&str, IPart) -> Option<T>) -> Option<T> {
    let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
    let all = all.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE).ok()?;
    (0..all.GetCount().ok()?).find_map(|i| {
        let output: IDeviceTopology = all.Item(i).ok()?.Activate(CLSCTX_ALL, None).ok()?;
        let output = output.GetConnector(0).ok()?;
        let name = output.GetDeviceIdConnectedTo().ok()?;
        let text = name.to_string();
        CoTaskMemFree(Some(name.0.cast()));
        look(&text.ok()?, output.GetConnectedTo().ok()?.cast().ok()?)
    })
}
unsafe fn find(ids: &[hardware::Id]) -> Option<Voice> {
    outputs(|name, speaker| {
        if !is_card(name, ids) {
            return None;
        }
        let (all, parts) = walk(speaker).ok()?;
        let (volume, mute) = own_voice(&parts)?;
        Some(Voice {
            volume: control(&all[volume])?,
            mute: mute.and_then(|i| control(&all[i])),
        })
    })
}
/// Sets it if there's a value, and says what it is then. None if this headset's sound card has no
/// such volume.
pub fn card_voice(ids: &[hardware::Id], value: Option<i16>) -> Option<i16> {
    unsafe {
        let ready = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let now = find(ids).and_then(|voice| {
            if let Some(value) = value {
                voice.set(value).ok()?;
            }
            voice.read().ok()
        });
        if ready {
            CoUninitialize();
        }
        now
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind::*, *};

    fn card(parts: &[(Kind, &[usize])]) -> Vec<Part> {
        let part = |&(kind, from): &(Kind, &[usize])| Part {
            kind,
            from: from.into(),
        };
        parts.iter().map(part).collect()
    }
    #[test]
    fn the_own_voice_is_what_only_comes_from_the_microphone() {
        // Speaker, its mute and volume, and the mixer of both.
        let start: [(Kind, &[usize]); 5] = [
            (Jack, &[1]),
            (Mute, &[2]),
            (Volume, &[3]),
            (Other, &[4, 5]),
            (Stream, &[]),
        ];
        let with = |rest: &[(Kind, &[usize])]| own_voice(&card(&[&start[..], rest].concat()));
        assert_eq!(
            with(&[(Mute, &[6]), (Volume, &[7]), (Jack, &[])]),
            Some((6, Some(5)))
        );
        assert_eq!(with(&[(Volume, &[6]), (Jack, &[])]), Some((5, None)));
        // No microphone in it, or no volume for it.
        assert_eq!(with(&[(Volume, &[6]), (Stream, &[])]), None);
        assert_eq!(with(&[(Other, &[6]), (Jack, &[])]), None);
        // Two volumes: which one it is isn't known.
        assert_eq!(with(&[(Volume, &[6]), (Volume, &[7]), (Jack, &[])]), None);
        // A card without a mixer.
        let plain = [(Jack, &[1][..]), (Volume, &[2]), (Stream, &[])];
        assert_eq!(own_voice(&card(&plain)), None);
        assert_eq!(own_voice(&[]), None);
        // One that goes in circles ends.
        assert_eq!(own_voice(&card(&[(Jack, &[1]), (Volume, &[0])])), None);
    }
    #[test]
    fn only_the_headsets_own_card_counts() {
        let id = |usb: &str| format!(r"{{2}}.\\?\usb#{usb}&mi_00#8&1&0&0000#{{6994ad04}}\global");
        let ids = [hardware::Id(0x1b1c, 0x0a6b)];
        assert!(is_card(&id("vid_1b1c&pid_0a6b"), &ids));
        assert!(is_card(&id("VID_1B1C&PID_0A6B"), &ids));
        assert!(!is_card(&id("vid_1532&pid_0552"), &ids));
    }
    #[test]
    fn levels_span_what_the_card_can_do() {
        let ends = (-42.0, 4.0);
        assert_eq!(decibels(10, ends), 4.0);
        assert!((decibels(5, ends) + 19.0).abs() < 0.01);
        for n in 1..=10 {
            assert_eq!(level(decibels(n, ends), ends), n);
        }
        // The quietest is still on, and cards can say nonsense.
        assert_eq!(level(-42.0, ends), 1);
        assert_eq!(level(0.0, (0.0, 0.0)), 10);
    }
    /// Only looks at the parts of this PC's own sound cards. USB ones are left alone.
    #[test]
    #[ignore]
    fn this_pc() {
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).unwrap();
            outputs::<()>(|name, speaker| {
                if !name.to_lowercase().contains("usb#") {
                    let (_, parts) = walk(speaker).unwrap();
                    println!("{name}\n{parts:?}\nown voice: {:?}", own_voice(&parts));
                }
                None
            });
            CoUninitialize();
        }
    }
}
