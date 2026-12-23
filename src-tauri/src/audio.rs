//! What headsets can do besides lights and battery: only the commands, from public research on each
//! model. Which of them a model has is in the support list. Logitech's say it themselves; see
//! devices/logitech.rs.
use crate::{
    headset_frames::*,
    peripherals::{
        padded,
        Packet::{self, *},
        ANY, OWN,
    },
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Setting {
    /// 0 off, 1 lets sound from outside in, 2 noise cancelling.
    Noise,
    NoiseLevel,
    /// How much is let in.
    Transparency,
    /// The own voice in the headset.
    Sidetone,
    Mic,
    MicNoise,
    /// Brightness of the light that shows a muted microphone.
    MuteLight,
    /// One of the headset's own sounds.
    Preset,
    /// Each band's gain, in half decibels.
    Eq,
    Limiter,
    Voice,
    /// Whether Bluetooth turns on with the headset.
    Bluetooth,
    /// The game's sound during a Bluetooth call: 0 stays, 1 lower, 2 muted.
    Calls,
    /// Keeps the phone from interrupting.
    Dnd,
    /// Idle minutes until the headset turns itself off, 0 for never.
    Off,
}
/// How a headset takes its settings, as the support list names it.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Audio {
    Arctis1,
    Arctis7,
    Arctis7Plus,
    Arctis9,
    ArctisPro,
    Nova3,
    Nova3p,
    Nova4,
    Nova5,
    Nova7,
    Nova7Gen2,
    NovaPro,
    NovaElite,
    GameBuds,
    CloudAlpha,
    Cloud2,
    Cloud3s,
    Void,
    Virtuoso,
    /// Like the Virtuoso, but its own voice is up to devices/sound_card.rs.
    Hs80,
    /// The Cloud III Wireless.
    Cloud3,
    CloudCore,
    /// The wired Cloud III.
    CloudWired,
    CloudAlpha2,
    CloudAlphaS,
    /// HyperX's Cloud II Wireless and Flight S from when it was Kingston's.
    Kingston,
    VoidV2,
    /// Driven by devices/headset.rs.
    Barracuda,
    /// Driven by devices/kraken.rs.
    KrakenV3Pro,
    SharkV2,
    SharkV3,
    SharkV3Pro,
    AstroA50,
    /// Driven by devices/centurion.rs.
    GProX2,
    G522,
    G325,
    Inzone,
    Maxwell,
}
/// A setting of the headset, for its page.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Control {
    pub id: Setting,
    /// The values it takes, in rising order.
    pub options: Vec<i16>,
    /// What each is called, where the headset's own names are known.
    pub names: Vec<&'static str>,
    /// The equalizer's bands, in Hz.
    pub bands: Vec<u16>,
    /// Empty while unknown; for the equalizer one of each band.
    pub value: Vec<i16>,
    /// What else there is to know about it on this model.
    pub note: &'static str,
}
impl Control {
    pub fn takes(&self, value: &[i16]) -> bool {
        value.len() == self.bands.len().max(1) && value.iter().all(|v| self.options.contains(v))
    }
}
/// The Barracuda X's registers and what to write to them, in this order. Tested on one by
/// github.com/Ar4ikov/openrazer-win, except for the equalizer, which was only read there.
pub fn barracuda(s: Setting, value: &[i16]) -> Option<Vec<(u8, Vec<u8>)>> {
    let register = barracuda_register(s)?;
    Some(match s {
        // 5 is flat. The last curve is the one with these bands.
        Eq => vec![
            (register, value.iter().map(|v| (v / 2 + 5) as u8).collect()),
            (0x13, vec![0xff]),
        ],
        _ => vec![(register, vec![*value.first()? as u8])],
    })
}
pub fn barracuda_register(s: Setting) -> Option<u8> {
    Some(match s {
        Preset => 0x13,
        Eq => 0x15,
        Dnd => 0x27,
        Off => 0x2c,
        _ => return None,
    })
}
/// What such a register says.
pub fn barracuda_value(s: Setting, data: &[u8]) -> Vec<i16> {
    let value = |b: &u8| match s {
        Eq => (*b as i16 - 5) * 2,
        _ => *b as i16,
    };
    data.iter().map(value).collect()
}
use {Audio::*, Setting::*};
/// All of the Cloud Alpha 2's sound settings: 4 is sidetone, 5 its level and 11 the preset. None if
/// it doesn't look like that.
fn alpha2_block(answer: &[u8]) -> Option<[u8; 12]> {
    let all: [u8; 12] = answer.get(4..16)?.try_into().ok()?;
    (all[4] < 2 && all[5] <= 20 && (1..=3).contains(&all[11])).then_some(all)
}
/// What the newer SteelSeries headsets call their minutes.
const MINUTES: [i16; 7] = [0, 1, 5, 10, 15, 30, 60];
/// How bright the Nova 5's four steps are.
const MUTE_LIGHT: [u8; 4] = [0, 1, 4, 10];
const BANDS: [u16; 10] = [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
const RAZER_BANDS: [u16; 10] = [31, 63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
const LOGITECH_BANDS: [u16; 10] = [20, 50, 125, 250, 500, 1000, 2500, 5000, 10000, 20000];
/// The equalizer of Logitech's newer headsets: each band's Hz, how wide it is, and its gain.
pub fn logitech_bands(value: &[i16]) -> Vec<u8> {
    let bands = LOGITECH_BANDS.iter().zip(value).flat_map(|(hz, half)| {
        let [high, low] = hz.to_be_bytes();
        // 20 steps for each decibel, from -6.
        [high, low, 22, 0, (120 + half * 10) as u8]
    });
    bands.collect()
}
/// A band of the BlackShark V3, in whole decibels with the sign in front.
fn shark_v3_gain(half: i16) -> u8 {
    let gain = (half / 2).unsigned_abs() as u8;
    if half < 0 {
        0x80 | gain
    } else {
        gain
    }
}
/// The sound that uses the bands the app sets, on Razer's.
pub const CUSTOM: i16 = 255;
impl Audio {
    pub fn control(self, id: Setting) -> Control {
        let most = match (self, id) {
            (_, Noise | Calls) => 2,
            (_, Limiter | Voice | Bluetooth | Dnd) | (CloudCore | G325, MicNoise) => 1,
            (
                Cloud2 | Cloud3 | Cloud3s | CloudAlpha | CloudAlphaS | CloudWired | Kingston,
                Sidetone,
            ) => 1,
            (AstroA50 | Maxwell, MicNoise) => 2,
            (CloudCore, Sidetone) => 11,
            (SharkV3 | SharkV3Pro, Sidetone) => 15,
            (CloudAlpha2, Sidetone) | (Inzone, Transparency) => 20,
            (GProX2, Sidetone) => 100,
            (G522 | G325, Sidetone) => 9,
            (AstroA50, Sidetone) => 6,
            (SharkV2 | VoidV2 | Inzone | Maxwell, Sidetone) => 10,
            (SharkV3Pro, NoiseLevel) => 4,
            (Maxwell, Preset) => 10,
            (Arctis1 | Arctis7, Sidetone) => 18,
            (ArctisPro, Sidetone) => 9,
            (Arctis9 | Nova3p | Nova5 | NovaElite | Void | Virtuoso | Hs80, Sidetone) => 10,
            (KrakenV3Pro, Sidetone) => 5,
            (Nova3p | Nova5, Mic) => 15,
            (Arctis7Plus | Nova4 | Nova7 | Nova7Gen2, Mic) => 7,
            (GameBuds, Transparency) => 3,
            (_, Mic | Transparency) | (ArctisPro | NovaPro | NovaElite, MuteLight) => 10,
            _ => 3,
        };
        let least = match (self, id) {
            (_, NoiseLevel | Transparency | Preset) => 1,
            (Arctis7Plus | NovaPro | NovaElite | GameBuds, Mic) | (NovaPro, MuteLight) => 1,
            _ => 0,
        };
        let options = match (self, id) {
            (Arctis7Plus | Nova4 | Cloud3s, Eq) => (-24..=24).collect(),
            (Barracuda | SharkV2, Eq) => (-10..=10).step_by(2).collect(),
            (SharkV3 | SharkV3Pro, Eq) => (-12..=12).step_by(2).collect(),
            (CloudAlphaS, Eq) => (-18..=18).collect(),
            (GProX2, Eq) => (-24..=24).step_by(2).collect(),
            (G522 | G325 | AstroA50, Eq) => (-12..=12).collect(),
            (_, Eq) => (-20..=20).collect(),
            (Barracuda, Preset) => vec![0, 7, 8, 9, CUSTOM],
            (SharkV2, Preset) => vec![7, 8, 9, CUSTOM],
            (Barracuda, Off) => vec![0, 5, 15, 30, 45, 60],
            (SharkV2 | SharkV3 | SharkV3Pro | KrakenV3Pro, Off) => vec![0, 15, 30, 45, 60],
            (Cloud3 | CloudCore, Off) => vec![0, 10, 20, 30],
            (Kingston, Off) => vec![0, 5, 10, 15, 20, 30],
            (Inzone, Off) => vec![0, 5, 15, 30, 60, 180],
            (Maxwell, Off) => vec![0, 5, 10, 15, 30, 45, 60, 90, 120, 240],
            (NovaPro | NovaElite, Off) => MINUTES.into(),
            (ArctisPro, Off) => vec![0, 10, 20, 30, 60, 90],
            (_, Off) => vec![0, 5, 10, 15, 30, 45, 60, 90],
            _ => (least..=most).collect(),
        };
        Control {
            id,
            options,
            names: match (self, id) {
                (Barracuda, Preset) => vec!["Flat", "Game", "Music", "Movie", "Custom"],
                (SharkV2, Preset) => vec!["Game", "Music", "Movie", "Custom"],
                (Maxwell, Preset) => vec![
                    "Audeze",
                    "Treble boost",
                    "Bass boost",
                    "Immersive",
                    "Competition",
                    "Footsteps",
                    "Own 1",
                    "Own 2",
                    "Own 3",
                    "Own 4",
                ],
                (Maxwell, MicNoise) => vec!["Off", "Low", "High"],
                (AstroA50, MicNoise) => vec!["Off", "Night", "Tournament"],
                _ => vec![],
            },
            bands: match (self, id) {
                (Barracuda | SharkV2 | SharkV3 | SharkV3Pro, Eq) => RAZER_BANDS.into(),
                (G522 | G325 | AstroA50, Eq) => LOGITECH_BANDS.into(),
                (GProX2, Eq) => vec![80, 240, 750, 2200, 6600],
                (_, Eq) => BANDS.into(),
                _ => vec![],
            },
            value: vec![],
            note: match (self, id) {
                (CloudAlphaS, Eq) => {
                    "Only heard while 7.1 is on. The headset forgets it when it's unplugged or 7.1 is turned on again, so apply it again then."
                }
                (SharkV3 | SharkV3Pro, Eq) => {
                    "Replaces the curve of the headset's sound that's on now, also for its own button."
                }
                (VoidV2, Sidetone) => "Turns noise cancelling off, on headsets that have it.",
                _ => "",
            },
        }
    }
    /// Whether its sound card in Windows sets this.
    pub fn by_sound_card(self, s: Setting) -> bool {
        (self, s) == (Hs80, Sidetone)
    }
    /// Whether devices/centurion.rs drives it.
    pub fn centurion(self) -> bool {
        matches!(self, GProX2 | G522 | G325)
    }
    /// The collection that takes the commands, as in Lamp::place.
    pub fn place(self) -> (i32, u16) {
        match self {
            Arctis1 => (3, 0xff43),
            Arctis7 => (5, 0xff43),
            Arctis9 | ArctisPro => (0, ANY),
            NovaPro => (4, ANY),
            Nova3 => (4, 0xffc0),
            CloudAlpha => (-1, ANY),
            Cloud2 => (-1, 0xff90),
            Cloud3s => (3, 0x01c0),
            Void => (0, 0xff00),
            Virtuoso | Hs80 | VoidV2 => (-1, 0xff42),
            Cloud3 | CloudCore => (3, OWN),
            CloudWired => (-1, 0x01c0),
            CloudAlpha2 => (-1, 0xff13),
            CloudAlphaS => (5, 0xff13),
            Kingston => (-1, ANY),
            SharkV2 => (3, 0xff00),
            SharkV3 | SharkV3Pro => (5, 0xff14),
            AstroA50 => (8, 0xff32),
            GProX2 | G522 | G325 => (3, 0xffa0),
            Inzone => (-1, 0xff04),
            Maxwell => (-1, 0xff13),
            _ => (3, 0xffc0),
        }
    }
    /// What sets it to a value its control takes, and makes the headset keep it. None if there's no
    /// known command.
    pub fn set(self, s: Setting, value: &[i16]) -> Option<Vec<Packet>> {
        let length = match self {
            Arctis1 | Arctis7 | Arctis9 | ArctisPro | NovaPro | CloudAlpha => 31,
            Cloud2 => 52,
            Cloud3 | CloudCore | CloudWired => 62,
            _ => 64,
        };
        let packet = |p: Vec<u8>| match self {
            Nova3 | Void | CloudWired => Feature(padded(&p, length)),
            _ => Write(padded(&p, length)),
        };
        if let Some(all) = self.framed(s, value) {
            return Some(all);
        }
        let mut all = vec![];
        for p in self.commands(s, value)? {
            if !all.is_empty() {
                all.push(Pause(20));
            }
            all.push(packet(p));
        }
        let save: &[u8] = match self {
            Arctis1 | Arctis7 | Nova3 | NovaPro => &[6, 9],
            NovaElite => &[1, 9],
            ArctisPro => &[0, 9, 0xaa],
            CloudAlpha | Cloud2 | Cloud3 | CloudCore | CloudWired | Cloud3s | Void | VoidV2
            | Virtuoso | Hs80 => &[],
            _ => &[0, 9],
        };
        if !save.is_empty() {
            all.extend([Pause(500), packet(save.into())]);
        }
        Some(all)
    }
    fn commands(self, s: Setting, value: &[i16]) -> Option<Vec<Vec<u8>>> {
        let n = *value.first()? as u8;
        let on = (n > 0) as u8;
        let seconds = |minutes: u8| (minutes as u16 * 60).to_be_bytes();
        // For those that take no level 0 next to their switch.
        let level = n.max(1);
        Some(match (self, s) {
            (Arctis1 | Arctis7, Sidetone) => vec![vec![6, 0x35, on, 0, n]],
            (Arctis1, Off) => vec![vec![6, 0x53, n]],
            (Arctis7, Off) => vec![vec![6, 0x51, n]],
            (Arctis9, Sidetone) => vec![vec![0, 6, 0, 0xc0 + (n as u16 * 61 / 10) as u8]],
            (Arctis9, Off) => vec![[&[0, 4, 0], &seconds(n)[..]].concat()],
            (ArctisPro, _) => {
                let (command, n) = match s {
                    Sidetone => (0x39, n),
                    Limiter => (0x27, n),
                    Off => (0x3c, n / 10),
                    MuteLight => (0x3e, n),
                    Bluetooth => (0x62, n),
                    _ => return None,
                };
                vec![vec![0, command, 0xaa, n]]
            }
            (CloudAlpha, Sidetone) => vec![vec![0x21, 0xbb, 0x10, n]],
            (CloudAlpha, Off) => vec![vec![0x21, 0xbb, 0x12, n]],
            (CloudAlpha, Voice) => vec![vec![0x21, 0xbb, 0x13, n]],
            (Cloud2, Off) => vec![vec![6, 0xff, 0xbb, 0x22, n]],
            (Cloud2, Sidetone) => vec![vec![6, 0xff, 0xbb, 0x21, n]],
            (Cloud3 | CloudCore, Off) => vec![vec![0x66, 2, n]],
            (Cloud3, Sidetone) => vec![vec![0x66, 1, n]],
            (CloudCore, Sidetone) => {
                let mut all = vec![vec![0x66, 1, on]];
                if n > 0 {
                    all.push(vec![0x66, 5, n.wrapping_sub(6)]);
                }
                all
            }
            (CloudCore, MicNoise) => vec![vec![0x66, 0x0f, n]],
            (CloudWired, Sidetone) => vec![vec![0x20, 0x86, n]],
            (Cloud3s, _) => {
                let command = |rest: &[u8]| [&[12, 2, 3, 0, 0], rest].concat();
                match s {
                    Sidetone => vec![command(&[0x0d, n])],
                    Off => {
                        let [high, low] = if n == 0 { [0x7a, 0xc0] } else { seconds(n) };
                        vec![command(&[0x4a, high, low])]
                    }
                    Eq => (0..)
                        .zip(value)
                        .map(|(i, half)| {
                            let [high, low] = (half * 50).to_be_bytes();
                            let last = (i as usize + 1 == value.len()) as u8;
                            command(&[0x5f, i, high, low, last])
                        })
                        .collect(),
                    _ => return None,
                }
            }
            (Void, Sidetone) => {
                let level = 200 + (n as u16 * 55 / 10) as u8;
                vec![vec![0xff, 11, 0, 0xff, 4, 14, 0xff, 5, 1, 4, 0, level]]
            }
            (Hs80, Sidetone) => return None,
            (Virtuoso | Hs80 | VoidV2, _) => {
                let write = |property, value: u32| {
                    [&[2, 9, 1, property, 0], &value.to_le_bytes()[..]].concat()
                };
                let (switches, amount, value): (&[u8], _, _) = match (self, s) {
                    // Noise cancelling has to be off for it.
                    (VoidV2, Sidetone) if n > 0 => (&[0xd1, 0x46], 0x47, n as u32 * 100),
                    (_, Sidetone) => (&[0x46], 0x47, n as u32 * 100),
                    (_, Off) => (&[0x0d], 0x0e, n as u32 * 60_000),
                    _ => return None,
                };
                // The Void's switches say whether it's muted.
                let on = on ^ ((self, s) == (VoidV2, Sidetone)) as u8;
                // It only listens while an app is in charge. Then its own mode comes back.
                let mut all = vec![write(3, 2)];
                if self == VoidV2 {
                    all.insert(0, vec![2, 8, 1, 3, 0, 2]);
                }
                all.extend(switches.iter().map(|s| write(*s, on as u32)));
                if n > 0 {
                    all.push(write(amount, value));
                }
                all.push(write(3, 1));
                all
            }
            (
                Arctis9 | CloudAlpha | Cloud2 | Cloud3 | CloudCore | CloudWired | CloudAlpha2
                | CloudAlphaS | Kingston | Void | Barracuda | KrakenV3Pro | SharkV2 | SharkV3
                | SharkV3Pro | AstroA50 | GProX2 | G522 | G325 | Inzone | Maxwell,
                _,
            ) => return None,
            // SteelSeries' newer headsets share most of their commands.
            _ => {
                let report = match self {
                    Arctis1 | Arctis7 | Nova3 | NovaPro => 6,
                    NovaElite => 1,
                    _ => 0,
                };
                let index = |list: &[i16]| list.iter().position(|m| *m == value[0]);
                let rest = match (self, s) {
                    (NovaElite, Sidetone) => vec![0x38, on, level],
                    (_, Sidetone) => vec![0x39, n],
                    (_, Mic) => vec![0x37, n],
                    (NovaElite, MicNoise) => vec![0x3c, on, level],
                    (NovaPro | NovaElite, MuteLight) => vec![0xbf, n],
                    (Nova4, MuteLight) => vec![0xae, n, 1, 0x14],
                    (Nova5, MuteLight) => vec![0xae, *MUTE_LIGHT.get(n as usize)?],
                    (_, MuteLight) => vec![0xae, n],
                    (Arctis7Plus | Nova4 | Nova7 | NovaPro, Eq) => {
                        let flat = if matches!(self, Nova7 | NovaPro) {
                            20
                        } else {
                            24
                        };
                        let mut p = vec![0x33];
                        p.extend(value.iter().map(|half| (flat + half) as u8));
                        p
                    }
                    (Nova4 | Nova7 | Nova7Gen2, Limiter) => vec![0x3a, n],
                    (Nova3p | Nova5 | NovaElite | GameBuds, Limiter) => vec![0x27, n],
                    (Nova7 | Nova7Gen2 | NovaPro | NovaElite, Bluetooth) => vec![0xb2, n],
                    (Nova7 | Nova7Gen2 | NovaElite, Calls) => vec![0xb3, n],
                    (NovaPro | NovaElite, Off) => vec![0xc1, index(&MINUTES)? as u8],
                    (GameBuds, Off) => vec![0xc1, n],
                    (_, Off) => vec![0xa3, n],
                    (NovaElite | GameBuds, Noise) => vec![0xbd, n],
                    (NovaElite | GameBuds, NoiseLevel) => vec![0xb8, n],
                    (NovaElite | GameBuds, Transparency) => vec![0xb9, n],
                    _ => return None,
                };
                let mut all = vec![];
                if (self, s) == (NovaPro, Eq) {
                    // Its own curves are 0 to 3. This one can be changed.
                    all.push(vec![report, 0x2e, 4]);
                }
                all.push([&[report], &rest[..]].concat());
                all
            }
        })
    }
    /// The same for those that wrap their commands.
    fn framed(self, s: Setting, value: &[i16]) -> Option<Vec<Packet>> {
        let n = *value.first()? as u8;
        let on = (n > 0) as u8;
        Some(match (self, s) {
            (Kingston, Sidetone) => vec![Wake(6), kingston(0x19, n)],
            (Kingston, Off) => vec![Wake(6), kingston(0x18, n)],
            (SharkV2, _) => {
                let bands: Vec<u8> = value.iter().map(|half| (half / 2) as u8).collect();
                let sound = |preset| {
                    vec![
                        shark_v2(0x1e, &[]),
                        shark_v2(0x93, &[preset]),
                        shark_v2(0x9d, &[1]),
                    ]
                };
                let writes = match s {
                    Sidetone if n == 0 => vec![shark_v2(0x98, &[0])],
                    Sidetone => vec![shark_v2(0x98, &[1]), shark_v2(0x99, &[n])],
                    Dnd => vec![shark_v2(0xa7, &[n])],
                    Off => vec![shark_v2(0xac, &[n])],
                    Preset => sound(n),
                    Eq => [sound(CUSTOM as u8), vec![shark_v2(0x95, &bands)]].concat(),
                    _ => return None,
                };
                // The first one only wakes the link up.
                let mut all = shark_v2_remote(true).to_vec();
                for write in writes {
                    all.extend(shark_v2_remote(true));
                    all.push(write);
                }
                // Razer's own app leaves it on after a sound.
                all.extend(shark_v2_remote([Preset, Eq].contains(&s)));
                all
            }
            (SharkV3 | SharkV3Pro, Sidetone) => {
                vec![shark_v3(0x98, &[1]), Pause(50), shark_v3(0x99, &[n])]
            }
            (SharkV3 | SharkV3Pro, Off) => vec![shark_v3(0xac, &[n])],
            (SharkV3 | SharkV3Pro, Voice) => vec![shark_v3(0xe5, &[0, n])],
            (AstroA50, Sidetone) => vec![astro(9, 0x1c, &[1, 0xff, n])],
            (AstroA50, MicNoise) => vec![astro(0x14, 0x2d, &[*[0, 1, 4].get(n as usize)?])],
            (AstroA50, Eq) => {
                vec![astro(
                    0x0d,
                    0x2c,
                    &[&[1, 3, 0], &logitech_bands(value)[..]].concat(),
                )]
            }
            (Inzone, Off) => vec![inzone(0x81, &[n, n])],
            (Inzone, Sidetone) => vec![inzone(0x23, &[n, 0xff])],
            (Inzone, Voice) => vec![inzone(0x84, &[n])],
            (Inzone, Bluetooth) => vec![inzone(0x63, &[n])],
            (Maxwell, Off) => {
                let [low, high] = (n as u16 * 60).to_le_bytes();
                let half = [on, 0, low, high];
                vec![maxwell(
                    &[&[0x82, 0x2c, 1, 0], &half[..], &half[..]].concat(),
                )]
            }
            (Maxwell, _) => {
                let (key, value) = match s {
                    Preset => (0, n),
                    Voice => (0x20, 7 * on),
                    MicNoise => (0x24, n),
                    Limiter => (0x28, if n > 0 { 0x88 } else { 0x8e }),
                    _ => return None,
                };
                vec![maxwell(&[0, 9, key, 0, value])]
            }
            _ => return None,
        })
    }
    /// What to ask before some settings can be changed, because they're only a part of a command.
    pub fn first(self, s: Setting) -> Vec<Packet> {
        match (self, s) {
            (CloudAlpha2, _) => vec![Write(padded(&[0x60, 2], 64))],
            (CloudAlphaS, _) => vec![alpha_s(9)],
            // Which of the nine sounds is on. Asked slowly, because too much can drop the V3's link.
            (SharkV3 | SharkV3Pro, Eq) => {
                let mut all: Vec<_> = (0..9)
                    .flat_map(|slot| [Pause(120), shark_v3(0x60, &[slot])])
                    .collect();
                all.remove(0);
                all
            }
            (SharkV3Pro, Noise | NoiseLevel) => vec![shark_v3(0x12, &[])],
            (Inzone, Noise | Transparency) => vec![inzone(0x41, &[])],
            (Maxwell, Sidetone) => vec![maxwell(&[0x83, 0x2c, 7, 0]), maxwell(&[1, 9, 0x2d, 0])],
            _ => vec![],
        }
    }
    /// Like `set` for those, with the answers.
    pub fn change(self, s: Setting, value: &[i16], now: &[Vec<u8>]) -> Option<Vec<Packet>> {
        let n = *value.first()? as u8;
        let at = |i: usize| now.first()?.get(i).copied();
        Some(match (self, s) {
            (CloudAlpha2, _) => {
                let mut all = alpha2_block(now.first()?)?;
                match s {
                    Sidetone => {
                        all[4] = (n > 0) as u8;
                        if n > 0 {
                            all[5] = n;
                        }
                    }
                    Preset => all[11] = n,
                    _ => return None,
                }
                vec![Write(padded(&[&[0x60, 1], &all[..]].concat(), 64))]
            }
            (CloudAlphaS, Sidetone) if at(14)? & 1 == n => vec![],
            (CloudAlphaS, Sidetone) => vec![alpha_s(7)],
            (CloudAlphaS, Eq) if at(12)? & 2 > 0 => {
                let bands = || (0..).zip(BANDS.into_iter().zip(value));
                let ear = |ear| bands().map(move |(i, (hz, half))| alpha_s_band(ear, i, hz, *half));
                ear(0).chain(ear(1)).collect()
            }
            (SharkV3 | SharkV3Pro, Eq) if now.len() == 9 => {
                let mut active = now.iter().filter(|r| r.get(16) == Some(&1));
                let (Some(on), None) = (active.next(), active.next()) else {
                    return None;
                };
                let slot = *on.get(13)?;
                let bands = value.iter().map(|half| shark_v3_gain(*half));
                let curve: Vec<u8> = [slot].into_iter().chain(bands).collect();
                let Write(end) = shark_v3(0xe1, &[2]) else {
                    return None;
                };
                vec![
                    shark_v3(0xe1, &[1]),
                    shark_v3(0x95, &curve),
                    // It has to end, whatever came of it.
                    Tell(end),
                    Pause(50),
                    shark_v3(0x60, &[slot]),
                    shark_v3(0x15, &[slot]),
                ]
            }
            (SharkV3Pro, Noise) => {
                let mode = *[0, 80, 1].get(n as usize)?;
                // Only noise cancelling has levels.
                let level = if n == 2 { at(14)?.clamp(1, 4) } else { n };
                vec![shark_v3(0x92, &[mode, level])]
            }
            (SharkV3Pro, NoiseLevel) => vec![shark_v3(0x92, &[1, n])],
            (Inzone, _) => {
                let mut all = [at(13)?, at(14)?, at(15)?, at(16)?];
                match s {
                    Noise => all[0] = *[0, 2, 1].get(n as usize)?,
                    Transparency => all[1] = n,
                    _ => return None,
                }
                vec![inzone(0x41, &all)]
            }
            (Maxwell, Sidetone) => {
                let was_on = (at(9)? == 0).then_some(at(12)?)? > 0;
                let most = now.get(1).filter(|r| r.get(11) == Some(&0));
                let most = most.and_then(|r| r.get(12).copied()).filter(|m| *m > 0);
                let mut all = vec![];
                if was_on != (n > 0) {
                    all.push(maxwell(&[0x82, 0x2c, 7, 0, (n > 0) as u8]));
                }
                if n > 0 {
                    let level = n as u16 * most.unwrap_or(31) as u16 / 10;
                    all.push(maxwell(&[0, 9, 0x2c, 0, level.max(1) as u8]));
                }
                all
            }
            _ => return None,
        })
    }
    /// Why the headset can't be changed as it is now, if the answers to `first` say so.
    pub fn refuses(self, s: Setting, now: &[Vec<u8>]) -> Option<&'static str> {
        let surround = now.first()?.get(12)? & 2 > 0;
        ((self, s) == (CloudAlphaS, Eq) && !surround)
            .then_some("Turn on 7.1 with the button on the headset's control box first.")
    }
    /// Whether the headset answers each command of this setting, so that `took` can check them.
    pub fn confirms(self, s: Setting) -> bool {
        matches!((self, s), (CloudAlphaS | SharkV3 | SharkV3Pro, Eq))
    }
    /// Whether the last answers show that it has the value now.
    pub fn took(self, value: &[i16], answers: &[Vec<u8>]) -> bool {
        if self == CloudAlphaS {
            return true;
        }
        let [.., slot, bands] = answers else {
            return false;
        };
        let wanted = value.iter().map(|half| shark_v3_gain(*half));
        slot.get(16) == Some(&1) && bands.iter().skip(14).take(10).copied().eq(wanted)
    }
    /// Whether this is the answer to what was sent.
    pub fn fits(self, sent: &[u8], got: &[u8]) -> bool {
        let same = |s: usize, g: usize| got.get(g).is_some_and(|b| sent.get(s) == Some(b));
        let is = |i: usize, b: u8| got.get(i) == Some(&b);
        match self {
            Kingston => is(0, 0x0b) && is(2, 0xbb) && same(15, 3),
            CloudAlpha2 => is(0, sent[0] + 1) && same(1, 1),
            CloudAlphaS => {
                let done = got.get(5).is_some_and(|b| b & 0x80 > 0);
                is(0, 6) && same(4, 4) && done && (sent[4] == 0x9b || same(6, 6))
            }
            SharkV2 => same(10, 12) && is(13, 1),
            SharkV3 | SharkV3Pro => {
                // Those about one of its sounds name it.
                let about = !matches!(sent[10], 0x15 | 0x60) || same(13, 13);
                got.len() == 64
                    && same(9, 9)
                    && same(10, 10)
                    && is(11, 1)
                    && about
                    && check(got) == got[62]
            }
            AstroA50 => is(0, 2) && is(1, 0x0c) && same(4, 4) && got[2] > 3,
            Inzone => is(6, 0x96) && is(8, 0x14) && same(9, 9) && same(11, 11) && same(12, 12),
            Maxwell => {
                // The battery level comes after a first answer without it.
                let kind = if sent[7] == 0xd6 { 0x5d } else { 0x5b };
                let which = match sent[7] {
                    1 => same(9, 9),
                    0x83 => same(9, 10),
                    _ => true,
                };
                is(0, 7) && is(4, kind) && same(7, 7) && same(8, 8) && which
            }
            Cloud2 => got.starts_with(&sent[..4]),
            CloudAlpha => got.starts_with(&sent[..3]),
            // Reports without a number are answered without the 0.
            _ if sent[0] == 0 => same(1, 0),
            _ => got.starts_with(&sent[..2]),
        }
    }
    /// What to ask for the current settings, if the headset tells them.
    pub fn questions(self) -> Vec<Packet> {
        let plain = |all: &[&[u8]]| all.iter().map(|q| Write(padded(q, 64))).collect();
        let short = |all: &[&[u8]]| all.iter().map(|q| Write(padded(q, 31))).collect();
        match self {
            NovaPro => short(&[&[6, 0x20], &[6, 0xb0]]),
            NovaElite => short(&[&[1, 0xb0]]),
            GameBuds => short(&[&[0, 0xb0]]),
            Nova7Gen2 => short(&[&[0, 0x20], &[0, 0xa0], &[0, 0xb0]]),
            Nova3p | Nova5 => short(&[&[0, 0xa0]]),
            CloudAlpha => short(&[&[0x21, 0xbb, 7], &[0x21, 0xbb, 5], &[0x21, 0xbb, 9]]),
            Cloud2 => [7, 6]
                .map(|c| Write(padded(&[6, 0xff, 0xbb, c], 52)))
                .into(),
            Cloud3 => plain(&[&[0x66, 0x85], &[0x66, 0x84]]),
            // The level first, because the switch has the last word.
            CloudCore => plain(&[&[0x66, 0x85], &[0x66, 0x8d], &[0x66, 0x88], &[0x66, 0x84]]),
            Kingston => vec![Wake(6), kingston(0x1a, 0)],
            CloudAlpha2 | CloudAlphaS => self.first(Sidetone),
            SharkV2 => {
                let mut all = shark_v2_remote(true).to_vec();
                for register in [0x13, 0x15, 0x27, 0x2c, 0x19, 0x18] {
                    all.extend(shark_v2_remote(true));
                    all.push(shark_v2(register, &[]));
                }
                all.extend(shark_v2_remote(false));
                all
            }
            SharkV3Pro => vec![
                shark_v3(0x12, &[]),
                shark_v3(0x19, &[]),
                shark_v3(0x2c, &[]),
                shark_v3(0x65, &[0]),
            ],
            Inzone => [0x41, 0x23, 0x81, 0x84, 0x63]
                .map(|e| inzone(e, &[]))
                .into(),
            Maxwell => vec![
                maxwell(&[1, 9, 0, 0]),
                maxwell(&[1, 9, 0x20, 0]),
                maxwell(&[1, 9, 0x24, 0]),
                maxwell(&[1, 9, 0x28, 0]),
                maxwell(&[0x83, 0x2c, 1, 0]),
                maxwell(&[0x83, 0x2c, 7, 0]),
            ],
            _ => vec![],
        }
    }
    /// The settings in the answer to one of them, whose first byte is the last of the question
    /// for those without report numbers.
    pub fn known(self, question: &[u8], answer: &[u8]) -> Vec<(Setting, Vec<i16>)> {
        // Where the question says what it's about.
        let about = match self {
            Cloud2 => 3,
            CloudAlpha => 2,
            SharkV2 | SharkV3Pro => 10,
            Inzone | Maxwell => 9,
            _ => 1,
        };
        let about = question.get(about).copied().unwrap_or(0);
        let places: &[(usize, Setting)] = match (self, about) {
            (NovaPro, 0x20) => &[(17, Mic), (18, Sidetone)],
            (NovaPro, _) => &[(2, Bluetooth), (11, MuteLight), (12, Off)],
            (NovaElite, _) => &[
                (2, Bluetooth),
                (3, Calls),
                (8, Transparency),
                (10, Noise),
                (11, MuteLight),
                (12, Off),
                (16, NoiseLevel),
            ],
            (GameBuds, _) => &[(7, Transparency), (8, NoiseLevel), (9, Noise), (11, Off)],
            (Nova7Gen2, 0x20) => &[(1, Mic), (2, Sidetone), (3, Limiter)],
            (Nova7Gen2, 0xb0) => &[(7, Bluetooth), (8, Calls)],
            (Nova7Gen2 | Nova5, _) => &[(1, Off), (2, MuteLight)],
            (Nova3p, _) => &[(1, Off)],
            (Cloud2, 7) => &[(4, Off)],
            (Cloud2, 6) => &[(4, Sidetone)],
            (CloudAlpha, 7) => &[(3, Off)],
            (CloudAlpha, 5) => &[(3, Sidetone)],
            (CloudAlpha, 9) => &[(3, Voice)],
            (Cloud3 | CloudCore, 0x85) => &[(2, Off)],
            (Cloud3, 0x84) | (CloudCore, 0x84 | 0x88) => &[(2, Sidetone)],
            (CloudCore, 0x8d) => &[(2, MicNoise)],
            (Kingston, _) => &[(4, Off)],
            (CloudAlpha2, _) if alpha2_block(answer).is_some() => &[(8, Sidetone), (15, Preset)],
            (CloudAlphaS, _) => &[(14, Sidetone)],
            (SharkV2, 0x13) => &[(15, Preset)],
            (SharkV2, 0x15) => &[(15, Eq)],
            (SharkV2, 0x27) => &[(15, Dnd)],
            (SharkV2, 0x2c) => &[(15, Off)],
            (SharkV2, 0x18 | 0x19) => &[(15, Sidetone)],
            (SharkV3Pro, 0x12) => &[(13, Noise), (14, NoiseLevel)],
            (SharkV3Pro, 0x19) => &[(13, Sidetone)],
            (SharkV3Pro, 0x2c) => &[(13, Off)],
            (SharkV3Pro, 0x65) => &[(14, Voice)],
            (Inzone, 0x41) => &[(13, Noise), (14, Transparency)],
            (Inzone, 0x23) => &[(13, Sidetone)],
            (Inzone, 0x81) => &[(13, Off)],
            (Inzone, 0x84) => &[(13, Voice)],
            (Inzone, 0x63) => &[(13, Bluetooth)],
            // A refusal has something other than 0 there.
            (Maxwell, 1 | 7) if answer.get(9) != Some(&0) => &[],
            (Maxwell, 0 | 0x20 | 0x24 | 0x28) if answer.get(11) != Some(&0) => &[],
            (Maxwell, 0) => &[(12, Preset)],
            (Maxwell, 0x20) => &[(12, Voice)],
            (Maxwell, 0x24) => &[(12, MicNoise)],
            (Maxwell, 0x28) => &[(12, Limiter)],
            (Maxwell, 1) => &[(12, Off)],
            (Maxwell, 7) => &[(12, Sidetone)],
            _ => &[],
        };
        // What stands for each value, from 0 on.
        let nth = |all: &[u8], raw| all.iter().position(|v| *v == raw).map(|i| i as i16);
        let value = |&(at, s): &(usize, Setting)| {
            let raw = *answer.get(at)?;
            let value = match (self, s) {
                (NovaPro | NovaElite, Off) => *MINUTES.get(raw as usize)?,
                (Maxwell, Off) => {
                    let seconds = [*answer.get(14)?, *answer.get(15)?];
                    let minutes = u16::from_le_bytes(seconds) / 60;
                    return Some((s, vec![if raw > 0 { minutes as i16 } else { 0 }]));
                }
                // Any number of minutes can be set in the maker's app.
                (_, Off) => return Some((s, vec![raw as i16])),
                (Nova5, MuteLight) => nth(&MUTE_LIGHT, raw)?,
                (CloudAlpha2, Sidetone) if raw > 0 => *answer.get(9)? as i16,
                (CloudAlphaS, Sidetone) => (raw & 1) as i16,
                (CloudCore, Sidetone) if about == 0x88 => raw as i8 as i16 + 6,
                // This only says whether it's on, not how loud.
                (CloudCore | Maxwell, Sidetone) if raw > 0 => return None,
                (SharkV2, Sidetone) if about == 0x18 && raw > 0 => return None,
                (SharkV2, Eq) => {
                    let bands = answer.get(at..at + 10)?;
                    let bands: Vec<_> = bands.iter().map(|b| *b as i8 as i16 * 2).collect();
                    return self.control(s).takes(&bands).then_some((s, bands));
                }
                (SharkV3Pro, Noise) => nth(&[0, 80, 1], raw)?,
                (Inzone, Noise) => nth(&[0, 2, 1], raw)?,
                (Maxwell, Voice) => (raw > 0) as i16,
                (Maxwell, Limiter) => nth(&[0x8e, 0x88], raw)?,
                _ => raw as i16,
            };
            self.control(s).takes(&[value]).then_some((s, vec![value]))
        };
        places.iter().filter_map(value).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hardware::HEADSETS;

    /// The start of every packet, without the pauses.
    fn start<const N: usize>(all: &[Packet]) -> Vec<[u8; N]> {
        let start = |p: &Packet| match p {
            Write(b) | Feature(b) | Tell(b) | Poll(b, _) => Some(b[..N].try_into().unwrap()),
            Pause(_) | Wake(_) => None,
        };
        all.iter().filter_map(start).collect()
    }
    fn sent<const N: usize>(a: Audio, s: Setting, value: &[i16]) -> Vec<[u8; N]> {
        start(&a.set(s, value).unwrap())
    }
    /// What it says about settings with one value.
    fn says(a: Audio, question: &[u8], answer: &[u8]) -> Vec<(Setting, i16)> {
        a.known(question, answer)
            .into_iter()
            .map(|(s, v)| (s, v[0]))
            .collect()
    }
    #[test]
    fn steelseries_settings() {
        // On and off, then saved.
        assert_eq!(
            sent(Arctis1, Sidetone, &[9]),
            [[6, 0x35, 1, 0, 9], [6, 9, 0, 0, 0]]
        );
        assert_eq!(sent(Arctis7, Sidetone, &[0])[0], [6, 0x35, 0, 0, 0]);
        assert_eq!(sent(Arctis1, Off, &[30])[0], [6, 0x53, 30]);
        assert_eq!(sent(Arctis7, Off, &[30])[0], [6, 0x51, 30]);
        assert_eq!(sent(Arctis9, Sidetone, &[0])[0], [0, 6, 0, 0xc0]);
        assert_eq!(sent(Arctis9, Sidetone, &[10])[0], [0, 6, 0, 0xfd]);
        // Seconds.
        assert_eq!(
            sent(Arctis9, Off, &[10]),
            [[0, 4, 0, 2, 0x58], [0, 9, 0, 0, 0]]
        );
        assert_eq!(
            sent(ArctisPro, Off, &[30]),
            [[0, 0x3c, 0xaa, 3], [0, 9, 0xaa, 0]]
        );
        assert_eq!(sent(ArctisPro, Sidetone, &[9])[0], [0, 0x39, 0xaa, 9]);
        assert_eq!(sent(NovaPro, Off, &[15]), [[6, 0xc1, 4], [6, 9, 0]]);
        assert_eq!(sent(NovaPro, MuteLight, &[7])[0], [6, 0xbf, 7]);
        assert_eq!(sent(Nova7, Off, &[15]), [[0, 0xa3, 15], [0, 9, 0]]);
        assert_eq!(sent(Nova7, Limiter, &[1])[0], [0, 0x3a, 1]);
        assert_eq!(sent(Nova7, Calls, &[2])[0], [0, 0xb3, 2]);
        assert_eq!(sent(Nova5, Limiter, &[1])[0], [0, 0x27, 1]);
        assert_eq!(sent(Nova5, MuteLight, &[2])[0], [0, 0xae, 4]);
        assert_eq!(sent(Nova4, MuteLight, &[2])[0], [0, 0xae, 2, 1, 0x14]);
        assert_eq!(sent(Nova3p, Mic, &[15])[0], [0, 0x37, 15]);
        // The wired one only takes feature reports.
        assert!(matches!(&Nova3.set(Sidetone, &[2]).unwrap()[0],
            Feature(b) if b.len() == 64 && b[..3] == [6, 0x39, 2]));
    }
    #[test]
    fn noise_cancelling() {
        assert_eq!(sent(NovaElite, Noise, &[2]), [[1, 0xbd, 2], [1, 9, 0]]);
        assert_eq!(sent(NovaElite, NoiseLevel, &[3])[0], [1, 0xb8, 3]);
        assert_eq!(sent(NovaElite, Transparency, &[10])[0], [1, 0xb9, 10]);
        assert_eq!(sent(NovaElite, Off, &[60])[0], [1, 0xc1, 6]);
        // Its sidetone has a switch and a level that's never 0.
        assert_eq!(sent(NovaElite, Sidetone, &[4])[0], [1, 0x38, 1, 4]);
        assert_eq!(sent(NovaElite, Sidetone, &[0])[0], [1, 0x38, 0, 1]);
        assert_eq!(sent(NovaElite, MicNoise, &[0])[0], [1, 0x3c, 0, 1]);
        assert_eq!(sent(GameBuds, Noise, &[1])[0], [0, 0xbd, 1]);
        assert_eq!(sent(GameBuds, Off, &[30])[0], [0, 0xc1, 30]);
        // The Nova Pro's can only be read, so nothing is sent for it.
        assert_eq!(NovaPro.set(Noise, &[2]), None);
    }
    #[test]
    fn equalizers() {
        let mut curve = [0; 10];
        (curve[0], curve[9]) = (-20, 13);
        assert_eq!(
            sent(NovaPro, Eq, &curve),
            [
                [6, 0x2e, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                [6, 0x33, 0, 20, 20, 20, 20, 20, 20, 20, 20, 33],
                [6, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            ]
        );
        assert_eq!(sent::<4>(Nova7, Eq, &curve)[0], [0, 0x33, 0, 20]);
        assert_eq!(sent::<12>(Arctis7Plus, Eq, &curve)[0][11], 37);
        // Hundredths of a decibel, a packet for each band, the last one marked.
        let bands = sent(Cloud3s, Eq, &curve);
        assert_eq!(bands.len(), 10);
        assert_eq!(bands[0], [12, 2, 3, 0, 0, 0x5f, 0, 0xfc, 0x18, 0]);
        assert_eq!(bands[9], [12, 2, 3, 0, 0, 0x5f, 9, 0x02, 0x8a, 1]);
    }
    #[test]
    fn other_brands() {
        assert_eq!(sent(CloudAlpha, Sidetone, &[0]), [[0x21, 0xbb, 0x10, 0]]);
        assert_eq!(sent(CloudAlpha, Off, &[30]), [[0x21, 0xbb, 0x12, 30]]);
        assert_eq!(sent(CloudAlpha, Voice, &[0]), [[0x21, 0xbb, 0x13, 0]]);
        assert_eq!(sent(Cloud2, Off, &[30]), [[6, 0xff, 0xbb, 0x22, 30]]);
        let cloud3s = |s, v| sent::<8>(Cloud3s, s, &[v])[0];
        assert_eq!(cloud3s(Sidetone, 1), [12, 2, 3, 0, 0, 0x0d, 1, 0]);
        assert_eq!(cloud3s(Off, 10), [12, 2, 3, 0, 0, 0x4a, 0x02, 0x58]);
        assert_eq!(cloud3s(Off, 0), [12, 2, 3, 0, 0, 0x4a, 0x7a, 0xc0]);
        let set = Void.set(Sidetone, &[10]).unwrap();
        assert!(matches!(&set[..], [Feature(b)] if b.len() == 64
            && b[..12] == [0xff, 11, 0, 0xff, 4, 14, 0xff, 5, 1, 4, 0, 255]));
        // Taken over, set, and given back.
        assert_eq!(
            sent(Virtuoso, Sidetone, &[5]),
            [
                [2, 9, 1, 3, 0, 2, 0, 0, 0],
                [2, 9, 1, 0x46, 0, 1, 0, 0, 0],
                [2, 9, 1, 0x47, 0, 0xf4, 1, 0, 0],
                [2, 9, 1, 3, 0, 1, 0, 0, 0],
            ]
        );
        // Milliseconds.
        assert_eq!(
            sent(Virtuoso, Off, &[10])[2],
            [2, 9, 1, 0x0e, 0, 0xc0, 0x27, 9, 0]
        );
        assert_eq!(sent::<6>(Virtuoso, Off, &[0]).len(), 3);
    }
    #[test]
    fn more_hyperx() {
        assert_eq!(sent(Cloud2, Sidetone, &[1]), [[6, 0xff, 0xbb, 0x21, 1]]);
        assert_eq!(sent(CloudAlpha, Sidetone, &[1]), [[0x21, 0xbb, 0x10, 1]]);
        assert_eq!(sent(Cloud3, Sidetone, &[1]), [[0x66, 1, 1, 0]]);
        assert_eq!(sent(Cloud3, Off, &[20]), [[0x66, 2, 20, 0]]);
        // A switch, and a level from -5 to 5.
        assert_eq!(sent(CloudCore, Sidetone, &[0]), [[0x66, 1, 0]]);
        assert_eq!(
            sent(CloudCore, Sidetone, &[1]),
            [[0x66, 1, 1], [0x66, 5, 0xfb]]
        );
        assert_eq!(sent(CloudCore, Sidetone, &[11])[1], [0x66, 5, 5]);
        assert_eq!(sent(CloudCore, MicNoise, &[1]), [[0x66, 0x0f, 1]]);
        let set = CloudWired.set(Sidetone, &[1]).unwrap();
        assert!(matches!(&set[..], [Feature(b)] if b.len() == 62 && b[..4] == [0x20, 0x86, 1, 0]));
        assert_eq!(
            sent(Kingston, Off, &[30]),
            [[6, 0, 2, 0, 0x9a, 0, 0, 0x68, 0x4a, 0x8e, 0x0a, 0, 0, 0, 0xbb, 0x18, 30, 0]]
        );
        assert_eq!(
            sent::<18>(Kingston, Sidetone, &[1])[0][14..],
            [0xbb, 0x19, 1, 0]
        );

        assert_eq!(
            says(Cloud2, &[6, 0xff, 0xbb, 7], &[6, 0xff, 0xbb, 7, 25]),
            [(Off, 25)]
        );
        assert_eq!(
            says(CloudAlpha, &[0x21, 0xbb, 5], &[0x21, 0xbb, 5, 1]),
            [(Sidetone, 1)]
        );
        assert_eq!(
            says(Cloud3, &[0x66, 0x84], &[0x66, 0x84, 1]),
            [(Sidetone, 1)]
        );
        assert_eq!(
            says(CloudCore, &[0x66, 0x88], &[0x66, 0x88, 0xfb]),
            [(Sidetone, 1)]
        );
        // Its level counts only while it's on.
        assert_eq!(says(CloudCore, &[0x66, 0x84], &[0x66, 0x84, 1]), []);
        assert_eq!(
            says(CloudCore, &[0x66, 0x84], &[0x66, 0x84, 0]),
            [(Sidetone, 0)]
        );
        assert_eq!(
            says(CloudCore, &[0x66, 0x8d], &[0x66, 0x8d, 1]),
            [(MicNoise, 1)]
        );

        // The Alpha 2 takes all its settings at once, as it told them.
        assert!(CloudAlpha2.set(Sidetone, &[4]).is_none());
        assert_eq!(start::<3>(&CloudAlpha2.first(Sidetone)), [[0x60, 2, 0]]);
        let now = [0x61, 2, 0, 0, 1, 2, 3, 4, 0, 9, 6, 7, 8, 9, 10, 2, 0, 0];
        let change = |s, v| start::<14>(&CloudAlpha2.change(s, &[v], &[now.into()]).unwrap());
        assert_eq!(
            change(Sidetone, 12),
            [[0x60, 1, 1, 2, 3, 4, 1, 12, 6, 7, 8, 9, 10, 2]]
        );
        assert_eq!(change(Sidetone, 0)[0][6..8], [0, 9]);
        assert_eq!(change(Preset, 3)[0][13], 3);
        // Not what it looks like when it's right.
        let mut odd = now.to_vec();
        odd[15] = 9;
        assert_eq!(CloudAlpha2.change(Preset, &[1], &[odd]), None);
        assert_eq!(
            says(CloudAlpha2, &[0x60, 2], &now),
            [(Sidetone, 0), (Preset, 2)]
        );

        // The Alpha S can only be switched over.
        let mut now = vec![6, 0, 0, 0, 0x9b, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 1];
        let change = |v, now: &[u8]| CloudAlphaS.change(Sidetone, &[v], &[now.into()]).unwrap();
        assert!(change(1, &now).is_empty());
        assert_eq!(says(CloudAlphaS, &[6], &now), [(Sidetone, 1)]);
        now[14] = 2;
        assert!(
            matches!(&change(1, &now)[..], [Poll(p, 6)] if p.len() == 62 && p[4] == 0x9b && p[10] == 7)
        );
    }
    #[test]
    fn blacksharks() {
        let on = |on| [2, 0x80, 7, 0, 0, 0x50, 0x41, 0x0e, 0, 2, 0xe1, on, 0, 0, 0];
        // Its receiver has to pass each command on.
        assert_eq!(
            sent(SharkV2, Sidetone, &[4]),
            [
                on(1),
                on(1),
                [2, 0x80, 9, 0, 0, 0x50, 0x41, 8, 0, 4, 0x98, 0, 1, 1, 0],
                on(1),
                [2, 0x80, 9, 0, 0, 0x50, 0x41, 8, 0, 4, 0x99, 0, 1, 4, 0],
                on(0),
            ]
        );
        assert_eq!(
            sent::<15>(SharkV2, Off, &[30])[2][10..],
            [0xac, 0, 1, 30, 0]
        );
        assert_eq!(sent::<15>(SharkV2, Dnd, &[1])[2][10..], [0xa7, 0, 1, 1, 0]);
        let mut curve = [0; 10];
        (curve[0], curve[9]) = (-10, 4);
        let all = sent::<24>(SharkV2, Eq, &curve);
        assert_eq!(all[2][9..14], [3, 0x1e, 0, 0, 0]);
        assert_eq!(all[4][9..14], [4, 0x93, 0, 1, 0xff]);
        assert_eq!(all[6][9..14], [4, 0x9d, 0, 1, 1]);
        assert_eq!(
            all[8][9..],
            [13, 0x95, 0, 10, 0xfb, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0]
        );
        // It stays with the headset, as after Razer's own app.
        assert_eq!((all.len(), all[9][11]), (10, 1));
        assert_eq!(sent::<15>(SharkV2, Preset, &[8]).len(), 8);

        let set = |s, v| sent::<16>(SharkV3Pro, s, &[v]);
        assert_eq!(
            set(Sidetone, 7),
            [
                [2, 0, 0x60, 0, 0, 0, 5, 0, 0, 0x80, 0x98, 0, 1, 1, 0, 0],
                [2, 0, 0x60, 0, 0, 0, 5, 0, 0, 0x80, 0x99, 0, 1, 7, 0, 0],
            ]
        );
        assert_eq!(set(Off, 45)[0][10..14], [0xac, 0, 1, 45]);
        assert_eq!(set(Voice, 1)[0][10..15], [0xe5, 0, 2, 0, 1]);
        let whole = sent::<64>(SharkV3Pro, Off, &[45])[0];
        assert_eq!(whole.iter().fold(0, |a, b| a ^ b), 0);
        // Noise cancelling: off, on, or 80 to let sound in. The level goes along.
        assert_eq!(
            start::<13>(&SharkV3Pro.first(Noise))[0][9..],
            [0x80, 0x12, 0, 0]
        );
        let mut now = vec![0; 64];
        now[9..15].copy_from_slice(&[0x80, 0x12, 1, 2, 1, 3]);
        let change = |s, v| start::<16>(&SharkV3Pro.change(s, &[v], &[now.clone()]).unwrap());
        assert_eq!(change(Noise, 1)[0][10..15], [0x92, 0, 2, 80, 1]);
        assert_eq!(change(Noise, 2)[0][13..15], [1, 3]);
        assert_eq!(change(Noise, 0)[0][13..15], [0, 0]);
        assert_eq!(change(NoiseLevel, 4)[0][13..15], [1, 4]);
        let q = SharkV3Pro.first(Noise);
        let Write(q) = &q[0] else { panic!() };
        assert_eq!(says(SharkV3Pro, q, &now), [(Noise, 2), (NoiseLevel, 3)]);
    }
    #[test]
    fn hs80_and_kraken() {
        // Its own voice is no command, but Windows' own volume.
        assert!(Hs80.by_sound_card(Sidetone) && !Hs80.by_sound_card(Off));
        assert!(!Virtuoso.by_sound_card(Sidetone));
        assert_eq!(Hs80.set(Sidetone, &[3]), None);
        assert_eq!(Hs80.set(Off, &[30]), Virtuoso.set(Off, &[30]));
        assert_eq!(Hs80.place(), Virtuoso.place());
        assert_eq!(Hs80.control(Sidetone).options.len(), 11);
        assert_eq!(KrakenV3Pro.control(Sidetone).options.len(), 6);
        assert_eq!(KrakenV3Pro.control(Off).options, [0, 15, 30, 45, 60]);
        assert_eq!(KrakenV3Pro.set(Off, &[30]), None);
    }
    #[test]
    fn alpha_s_equalizer() {
        // Nothing else is known to work but 9 dB up and down.
        let c = CloudAlphaS.control(Eq);
        assert_eq!((c.options[0], c.options.len(), c.bands[0]), (-18, 37, 32));
        assert!(c.note.contains("7.1"));
        let mut curve = [0; 10];
        (curve[0], curve[9]) = (-6, 3);
        let mut now = vec![6, 0, 0, 0, 0x9b, 0x80, 0, 0, 0, 0, 0, 0, 2, 0, 0];
        assert_eq!(start::<11>(&CloudAlphaS.first(Eq))[0][10], 9);
        let all = CloudAlphaS.change(Eq, &curve, &[now.clone()]).unwrap();
        // Each has to be fetched, or the box stops listening.
        assert!(all.iter().all(|p| matches!(p, Poll(b, 6) if b.len() == 62)));
        let all = start::<31>(&all);
        // Every band for the left and the right ear.
        assert_eq!(all.len(), 20);
        assert_eq!(
            all[0],
            [
                6, 0, 0x0d, 0, 0x41, 0, 4, 0x30, 0x2b, 0xae, 0, 0, 0, 0, 0, 0, 0, 0, 32, 0, 0, 0,
                0, 0, 0x80, 0, 0, 0, 0x80, 0xfe, 0
            ]
        );
        assert_eq!(all[9][10..22], [9, 0, 0, 0, 0, 0, 0, 0, 0x80, 0x3e, 0, 0]);
        assert_eq!(all[9][26..30], [0, 0, 0xc0, 0]);
        assert_eq!((all[10][6], all[10][10]), (5, 0));
        // It would only be heard with 7.1 on.
        assert_eq!(CloudAlphaS.refuses(Eq, &[now.clone()]), None);
        now[12] = 1;
        assert!(CloudAlphaS
            .refuses(Eq, &[now.clone()])
            .unwrap()
            .contains("7.1"));
        assert_eq!(CloudAlphaS.change(Eq, &curve, &[now.clone()]), None);
        assert_eq!(CloudAlphaS.refuses(Sidetone, &[now]), None);
        // The answer names the command and the ear.
        assert!(CloudAlphaS.confirms(Eq) && !CloudAlphaS.confirms(Sidetone));
        let answer = |ear, done| [6, 0, 0, 0, 0x41, done, ear, 0];
        assert!(CloudAlphaS.fits(&all[0], &answer(4, 0x80)));
        assert!(!CloudAlphaS.fits(&all[0], &answer(5, 0x80)));
        assert!(!CloudAlphaS.fits(&all[0], &answer(4, 0)));
    }
    #[test]
    fn blackshark_v3_equalizer() {
        let answer = |register: u8, data: &[u8]| {
            let mut r = vec![2, 2, 0x60, 0, 0, 0, 0, 0, 0, 0x80, register, 1];
            r.push(data.len() as u8);
            r.extend(data);
            r.resize(64, 0);
            r[62] = check(&r);
            r
        };
        let slot = |slot, active| answer(0x60, &[slot, 3, 1, active, 7, 0]);
        let mut curve = [0; 10];
        (curve[0], curve[9]) = (-12, 4);
        for shark in [SharkV3, SharkV3Pro] {
            // Whole decibels, up to 6.
            let c = shark.control(Eq);
            assert_eq!(
                (c.options[..2].to_vec(), c.options.len()),
                (vec![-12, -10], 13)
            );
            assert_eq!(c.bands[0], 31);
            assert!(!c.note.is_empty());
            // Which of its nine sounds is on, asked slowly.
            let first = shark.first(Eq);
            let asked = start::<14>(&first);
            assert_eq!(asked.len(), 9);
            assert_eq!(asked[8][9..], [0x80, 0x60, 0, 1, 8]);
            assert_eq!(first.iter().filter(|p| **p == Pause(120)).count(), 8);
            let mut now: Vec<_> = (0..9).map(|i| slot(i, (i == 5) as u8)).collect();
            let all = shark.change(Eq, &curve, &now).unwrap();
            let sent = start::<24>(&all);
            assert_eq!(sent.len(), 5);
            assert_eq!(sent[0][10..14], [0xe1, 0, 1, 1]);
            assert_eq!(
                sent[1][9..],
                [0x80, 0x95, 0, 11, 5, 0x86, 0, 0, 0, 0, 0, 0, 0, 0, 2]
            );
            // The end is sent whatever it answers.
            assert_eq!(sent[2][10..14], [0xe1, 0, 1, 2]);
            assert!(all.iter().any(|p| matches!(p, Tell(b) if b[10] == 0xe1)));
            // Then both are read back.
            assert_eq!(sent[3][10..14], [0x60, 0, 1, 5]);
            assert_eq!(sent[4][10..14], [0x15, 0, 1, 5]);
            // Nothing is sent unless exactly one is on.
            assert_eq!(shark.change(Eq, &curve, &now[..8]), None);
            now[2] = slot(2, 1);
            assert_eq!(shark.change(Eq, &curve, &now), None);
            now[2] = slot(2, 0);
            now[5] = slot(5, 0);
            assert_eq!(shark.change(Eq, &curve, &now), None);

            assert!(shark.confirms(Eq) && !shark.confirms(Off));
            let bands = |last| answer(0x15, &[5, 0x86, 0, 0, 0, 0, 0, 0, 0, 0, last]);
            let ok = |slot, bands| shark.took(&curve, &[vec![], vec![], slot, bands]);
            assert!(ok(slot(5, 1), bands(2)));
            assert!(!ok(slot(5, 1), bands(3)) && !ok(slot(5, 0), bands(2)));
            assert!(!shark.took(&curve, &[]));
        }
        // An answer about another of them isn't the one.
        let Write(ask) = shark_v3(0x60, &[5]) else {
            panic!()
        };
        assert!(SharkV3.fits(&ask, &slot(5, 1)) && !SharkV3.fits(&ask, &slot(4, 1)));
    }
    #[test]
    fn a50_void_inzone_and_maxwell() {
        assert_eq!(
            sent(AstroA50, Sidetone, &[3]),
            [[2, 0x0c, 6, 0, 9, 0x1c, 1, 0xff, 3, 0]]
        );
        assert_eq!(
            sent(AstroA50, MicNoise, &[2]),
            [[2, 0x0c, 4, 0, 0x14, 0x2d, 4, 0]]
        );
        let mut curve = [0; 10];
        (curve[0], curve[9]) = (-12, 1);
        let eq = sent::<60>(AstroA50, Eq, &curve)[0];
        assert_eq!(
            eq[..15],
            [2, 0x0c, 56, 0, 0x0d, 0x2c, 1, 3, 0, 0, 20, 22, 0, 0, 0]
        );
        assert_eq!(eq[54..59], [0x4e, 0x20, 22, 0, 130]);

        // On is 0 here.
        assert_eq!(
            sent(VoidV2, Sidetone, &[5]),
            [
                [2, 8, 1, 3, 0, 2, 0],
                [2, 9, 1, 3, 0, 2, 0],
                [2, 9, 1, 0xd1, 0, 0, 0],
                [2, 9, 1, 0x46, 0, 0, 0],
                [2, 9, 1, 0x47, 0, 0xf4, 1],
                [2, 9, 1, 3, 0, 1, 0],
            ]
        );
        // Turning it off leaves noise cancelling alone.
        assert_eq!(
            sent(VoidV2, Sidetone, &[0]),
            [
                [2, 8, 1, 3, 0, 2],
                [2, 9, 1, 3, 0, 2],
                [2, 9, 1, 0x46, 0, 1],
                [2, 9, 1, 3, 0, 1],
            ]
        );
        assert!(VoidV2
            .control(Sidetone)
            .note
            .contains("noise cancelling off"));
        assert_eq!(sent::<6>(VoidV2, Off, &[0]).len(), 4);

        let p = sent::<17>(Inzone, Voice, &[1])[0];
        assert_eq!(
            p[..14],
            [2, 13, 1, 0, 0xfc, 9, 0x96, 0xc3, 0x41, 0x84, 2, 0x84, 1, 1]
        );
        assert_eq!(
            p[14],
            p[6..14].iter().fold(0, |a: u8, b| a.wrapping_add(*b))
        );
        assert_eq!(
            sent::<15>(Inzone, Off, &[180])[0][9..],
            [0x81, 2, 0x81, 1, 180, 180]
        );
        let mut now = [0; 64];
        now[..18].copy_from_slice(&[
            2, 16, 4, 0xff, 0, 0, 0x96, 0xc3, 0x14, 0x41, 0x10, 0x41, 1, 1, 12, 0xff, 1, 0,
        ]);
        let change = |s, v| start::<17>(&Inzone.change(s, &[v], &[now.into()]).unwrap());
        assert_eq!(change(Noise, 1)[0][13..], [2, 12, 0xff, 1]);
        assert_eq!(change(Transparency, 20)[0][13..], [1, 20, 0xff, 1]);
        let q = Inzone.first(Noise);
        let Write(q) = &q[0] else { panic!() };
        assert!(Inzone.fits(q, &now));
        assert_eq!(says(Inzone, q, &now), [(Noise, 2), (Transparency, 12)]);
        // From 0 to 10, as measured on this model.
        let p = sent::<16>(Inzone, Sidetone, &[10])[0];
        assert_eq!(p[..6], [2, 14, 1, 0, 0xfc, 10]);
        assert_eq!(p[9..15], [0x23, 2, 0x23, 1, 10, 0xff]);
        assert_eq!(Inzone.control(Sidetone).options.last(), Some(&10));
        let asked = Inzone.questions();
        let q = asked
            .iter()
            .find(|q| start::<10>(&[(*q).clone()])[0][9] == 0x23);
        let Some(Write(q)) = q else { panic!() };
        now[9..15].copy_from_slice(&[0x23, 0x10, 0x23, 1, 7, 0xff]);
        assert!(Inzone.fits(q, &now));
        assert_eq!(says(Inzone, q, &now), [(Sidetone, 7)]);

        assert_eq!(
            sent(Maxwell, Preset, &[3]),
            [[6, 9, 0x80, 5, 0x5a, 5, 0, 0, 9, 0, 0, 3]]
        );
        assert_eq!(sent::<12>(Maxwell, Voice, &[1])[0][7..], [0, 9, 0x20, 0, 7]);
        assert_eq!(
            sent::<12>(Maxwell, Limiter, &[0])[0][7..],
            [0, 9, 0x28, 0, 0x8e]
        );
        assert_eq!(
            sent::<19>(Maxwell, Off, &[10])[0][7..],
            [0x82, 0x2c, 1, 0, 1, 0, 0x58, 2, 1, 0, 0x58, 2]
        );
        assert_eq!(sent::<19>(Maxwell, Off, &[0])[0][11..], [0; 8]);
        // The switch is only sent if it has to change.
        let on = |v| vec![7, 10, 0, 5, 0x5b, 6, 0, 0x83, 0x2c, 0, 7, 0, v];
        let max = vec![7, 10, 0, 5, 0x5b, 6, 0, 1, 9, 0x2d, 0, 0, 20];
        let set = |v, now: &[Vec<u8>]| start::<12>(&Maxwell.change(Sidetone, &[v], now).unwrap());
        assert_eq!(
            set(5, &[on(0), max.clone()]),
            [
                [6, 9, 0x80, 5, 0x5a, 5, 0, 0x82, 0x2c, 7, 0, 1],
                [6, 9, 0x80, 5, 0x5a, 5, 0, 0, 9, 0x2c, 0, 10],
            ]
        );
        assert_eq!(set(10, &[on(1)]).len(), 1);
        assert_eq!(set(10, &[on(1)])[0][11], 31);
        assert_eq!(set(0, &[on(1), max.clone()])[0][7..], [0x82, 0x2c, 7, 0, 0]);
        assert!(set(0, &[on(0), max.clone()]).is_empty());
        let key = |k, v| vec![7, 10, 0, 5, 0x5b, 6, 0, 1, 9, k, 0, 0, v];
        let ask = |k| [6, 8, 0x80, 5, 0x5a, 4, 0, 1, 9, k, 0];
        assert!(Maxwell.fits(&ask(0x24), &key(0x24, 2)) && !Maxwell.fits(&ask(0x24), &key(0, 2)));
        assert_eq!(says(Maxwell, &ask(0x24), &key(0x24, 2)), [(MicNoise, 2)]);
        assert_eq!(says(Maxwell, &ask(0x20), &key(0x20, 7)), [(Voice, 1)]);
        assert_eq!(says(Maxwell, &ask(0x28), &key(0x28, 0x88)), [(Limiter, 1)]);
        let mut off = on(1);
        off.resize(20, 0);
        (off[10], off[14], off[15]) = (1, 0x58, 2);
        let ask = [6, 8, 0x80, 5, 0x5a, 4, 0, 0x83, 0x2c, 1, 0];
        assert!(Maxwell.fits(&ask, &off));
        assert_eq!(says(Maxwell, &ask, &off), [(Off, 10)]);
    }
    #[test]
    fn answers_are_told_from_other_reports() {
        // Those without report numbers leave the 0 out.
        assert!(Nova5.fits(&[0, 0xa0, 0], &[0xa0, 1]) && !Nova5.fits(&[0, 0xa0, 0], &[0xb0, 1]));
        assert!(NovaPro.fits(&[6, 0x20, 0], &[6, 0x20, 1]) && !NovaPro.fits(&[6, 0x20], &[6, 7]));
        assert!(!Cloud2.fits(&[6, 0xff, 0xbb, 7], &[6, 0xff, 0xbb, 6, 1]));
        assert!(
            CloudAlpha2.fits(&[0x60, 2], &[0x61, 2, 0])
                && !CloudAlpha2.fits(&[0x60, 2], &[0xff, 2])
        );
        let Write(ask) = shark_v2(0x21, &[]) else {
            panic!()
        };
        let mut r = vec![0; 64];
        (r[0], r[12], r[13], r[14], r[15]) = (2, 0x21, 1, 1, 80);
        assert!(SharkV2.fits(&ask, &r));
        r[12] = 0x2a;
        assert!(!SharkV2.fits(&ask, &r) && !SharkV2.fits(&ask, &[]));
        let Write(ask) = shark_v3(0x21, &[]) else {
            panic!()
        };
        let mut r = vec![0; 64];
        r[..14].copy_from_slice(&[2, 2, 0x60, 0, 0, 0, 5, 0, 0, 0x80, 0x21, 1, 1, 80]);
        r[62] = check(&r);
        assert!(SharkV3Pro.fits(&ask, &r));
        r[13] = 81;
        assert!(!SharkV3Pro.fits(&ask, &r));
    }
    #[test]
    fn barracuda_registers() {
        assert_eq!(barracuda(Preset, &[7]), Some(vec![(0x13, vec![7])]));
        assert_eq!(barracuda(Dnd, &[1]), Some(vec![(0x27, vec![1])]));
        assert_eq!(barracuda(Off, &[15]), Some(vec![(0x2c, vec![15])]));
        // The bands, then the curve that uses them. 5 is flat.
        let mut curve = [0; 10];
        (curve[0], curve[9]) = (-10, 4);
        let bands = vec![0, 5, 5, 5, 5, 5, 5, 5, 5, 7];
        assert_eq!(
            barracuda(Eq, &curve),
            Some(vec![(0x15, bands.clone()), (0x13, vec![0xff])])
        );
        assert_eq!(barracuda(Sidetone, &[1]), None);
        assert_eq!(barracuda_register(Eq), Some(0x15));
        assert_eq!(barracuda_value(Eq, &bands), curve);
        assert_eq!(barracuda_value(Preset, &[8]), [8]);
        let c = Barracuda.control(Preset);
        assert_eq!(c.options, [0, 7, 8, 9, 255]);
        assert_eq!(c.names.len(), 5);
        let c = Barracuda.control(Eq);
        assert_eq!((c.options[0], c.options.len(), c.bands[1]), (-10, 11, 63));
        assert_eq!(Barracuda.control(Off).options, [0, 5, 15, 30, 45, 60]);
    }
    #[test]
    fn what_a_headset_says() {
        let mut r = [0; 64];
        r[..2].copy_from_slice(&[1, 0xb0]);
        (r[2], r[3], r[8], r[10], r[11], r[12], r[16]) = (1, 2, 10, 2, 5, 4, 3);
        assert_eq!(
            says(NovaElite, &[1, 0xb0], &r),
            [
                (Bluetooth, 1),
                (Calls, 2),
                (Transparency, 10),
                (Noise, 2),
                (MuteLight, 5),
                (Off, 15),
                (NoiseLevel, 3)
            ]
        );
        assert_eq!(
            says(Nova7Gen2, &[0, 0x20], &[0x20, 7, 3, 1]),
            [(Mic, 7), (Sidetone, 3), (Limiter, 1)]
        );
        // What it can't be, or didn't say, stays unknown.
        assert_eq!(
            says(Nova5, &[0, 0xa0], &[0xa0, 25, 4]),
            [(Off, 25), (MuteLight, 2)]
        );
        assert_eq!(says(Nova5, &[0, 0xa0], &[0xa0, 25, 3]), [(Off, 25)]);
        assert_eq!(says(Nova5, &[0, 0xa0], &[0xa0]), []);
        // A curve.
        let Write(ask) = shark_v2(0x15, &[]) else {
            panic!()
        };
        let mut r = vec![0; 64];
        (r[15], r[24]) = (0xfb, 2);
        let mut curve = vec![0; 10];
        (curve[0], curve[9]) = (-10, 4);
        assert_eq!(SharkV2.known(&ask, &r), [(Eq, curve)]);
        r[16] = 12;
        assert_eq!(SharkV2.known(&ask, &r), []);
    }
    /// Each setting in the list can be sent at both ends of what it takes, and never one the model
    /// isn't known to have.
    #[test]
    fn the_list_only_names_what_can_be_set() {
        for d in HEADSETS.iter() {
            assert_eq!(d.audio.is_some(), !d.can.is_empty(), "{}", d.name);
            let Some(audio) = d.audio else { continue };
            for &s in &d.can {
                let c = audio.control(s);
                for v in [c.options[0], *c.options.last().unwrap()] {
                    let value = vec![v; c.bands.len().max(1)];
                    assert!(c.takes(&value));
                    let known = audio.set(s, &value).is_some()
                        || !audio.first(s).is_empty()
                        || barracuda(s, &value).is_some()
                        // These have their own tests.
                        || audio.centurion()
                        || audio == KrakenV3Pro
                        || audio.by_sound_card(s);
                    assert!(known, "{} {s:?}", d.name);
                }
                assert!(!c.takes(&[]) && !c.takes(&[999]), "{} {s:?}", d.name);
            }
        }
        let can = |name: &str| {
            let d = HEADSETS.iter().find(|d| d.name.contains(name)).unwrap();
            (d.can.contains(&Noise), d.can.contains(&Sidetone))
        };
        assert_eq!(can("Nova Elite"), (true, true));
        assert_eq!(can("GameBuds"), (true, true));
        assert_eq!(can("Nova Pro Wireless"), (false, true));
        assert_eq!(can("Nova 7P"), (false, false));
        assert_eq!(can("Barracuda"), (false, false));
        assert_eq!(can("VIRTUOSO RGB WIRELESS SE"), (false, false));
        assert_eq!(can("INZONE H9 II"), (true, true));
        assert_eq!(can("BlackShark V3 Pro"), (true, true));
        assert_eq!(can("HS80 MAX"), (false, true));
        assert_eq!(can("HS80 RGB"), (false, true));
        assert_eq!(can("Kraken V3 Pro"), (false, true));
        assert_eq!(can("VIRTUOSO MAX"), (false, true));
        // The ones whose curves are known.
        let eq = |name: &str| {
            let d = HEADSETS.iter().find(|d| d.name == name).unwrap();
            d.can.contains(&Eq)
        };
        assert!(eq("Cloud Alpha S") && eq("BlackShark V3") && eq("BlackShark V3 Pro"));
        assert!(eq("G PRO X 2 LIGHTSPEED"));
        assert!(!eq("Cloud Flight S") && !eq("Cloud Alpha 2 Wireless"));
    }
}
