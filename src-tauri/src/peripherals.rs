//! The packets that light and question keyboards, mice and headsets of other brands. Nothing here
//! saves to a device: what it shows by itself comes back when the app closes or it's replugged.
use serde::Deserialize;

type Rgb = [u8; 3];

/// Something to send to a device. The first byte is the report number.
#[derive(Clone, Debug, PartialEq)]
pub enum Packet {
    Write(Vec<u8>),
    Feature(Vec<u8>),
    /// Milliseconds the device needs before the next one.
    Pause(u64),
}
use Packet::*;

/// How a device's lights are driven, as the support lists name it.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lamp {
    Razer {
        matrix: Matrix,
        id: u8,
        rows: u8,
        cols: u8,
    },
    Corsair {
        leds: usize,
        /// Bytes in a packet.
        size: usize,
        register: u8,
        kind: Corsair,
    },
    /// SteelSeries Apex with a light under each key.
    Apex {
        direct: u8,
        length: usize,
        start: Start,
    },
    ApexTenZones,
    ApexEightZones,
    Aerox,
    AeroxWireless,
    /// A wireless Aerox on its cable.
    AeroxWirelessCable,
    #[serde(rename = "rival3")]
    Rival3,
    #[serde(rename = "rival3_wireless")]
    Rival3Wireless,
    #[serde(rename = "rival5")]
    Rival5,
    #[serde(rename = "rival100")]
    Rival100,
    #[serde(rename = "rival300")]
    Rival300,
    #[serde(rename = "rival600")]
    Rival600,
    #[serde(rename = "rival700")]
    Rival700,
    Sensei,
    /// HyperX.
    Origins,
    #[serde(rename = "elite2")]
    Elite2,
    #[serde(rename = "origins60")]
    Origins60,
    Haste,
    FpsPro,
    Raid,
    Surge,
    Dart,
    /// The device says what it has; see devices/logitech.rs.
    Logitech,
}
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Matrix {
    Extended,
    Standard,
    Linear,
}
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Corsair {
    /// Colors as all reds, all greens, all blues.
    Old,
    /// Says which of the two orders it takes.
    New,
    /// Colors as red, green, blue per LED.
    Fixed,
    K57,
}
/// Whether an Apex has to be told that the app takes over.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Start {
    None,
    /// Since firmware 1.19.7.
    NewFirmware,
    Always,
}
/// How to ask a device for its battery level.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Battery {
    /// With the transaction number it answers to.
    Razer(u8),
    Logitech,
    #[serde(rename = "cloud2")]
    Cloud2,
    #[serde(rename = "cloud3s")]
    Cloud3s,
    CloudAlpha,
    CloudFlight,
    #[serde(rename = "arctis1")]
    Arctis1,
    #[serde(rename = "arctis7")]
    Arctis7,
    #[serde(rename = "arctis7_plus")]
    Arctis7Plus,
    #[serde(rename = "arctis9")]
    Arctis9,
    ArctisPro,
    #[serde(rename = "nova5")]
    Nova5,
    #[serde(rename = "nova7")]
    Nova7,
    #[serde(rename = "nova7_gen2")]
    Nova7Gen2,
    NovaPro,
    Void,
    Virtuoso,
}
/// A battery level in percent, and whether it's charging.
pub type Level = (u8, bool);

/// How far right a key is, from 0 at Escape to 1 at the number pad, by its HID usage.
pub fn key_x(usage: u8) -> f64 {
    // Rows of neighbouring keys: where the first one is, in key widths, and the usages.
    const ROWS: [(f64, &[u8]); 16] = [
        (0.0, &[0x29]),
        (2.0, &[0x3a, 0x3b, 0x3c, 0x3d]),
        (6.5, &[0x3e, 0x3f, 0x40, 0x41]),
        (11.0, &[0x42, 0x43, 0x44, 0x45]),
        (15.2, &[0x46, 0x47, 0x48]),
        (
            0.0,
            &[
                0x35, 0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x2d, 0x2e, 0x2a,
            ],
        ),
        (15.2, &[0x49, 0x4a, 0x4b]),
        (
            0.2,
            &[
                0x2b, 0x14, 0x1a, 0x08, 0x15, 0x17, 0x1c, 0x18, 0x0c, 0x12, 0x13, 0x2f, 0x30, 0x31,
            ],
        ),
        (15.2, &[0x4c, 0x4d, 0x4e]),
        (
            0.4,
            &[
                0x39, 0x04, 0x16, 0x07, 0x09, 0x0a, 0x0b, 0x0d, 0x0e, 0x0f, 0x33, 0x34, 0x32, 0x28,
            ],
        ),
        (
            0.6,
            &[
                0xe1, 0x64, 0x1d, 0x1b, 0x06, 0x19, 0x05, 0x11, 0x10, 0x36, 0x37, 0x38, 0x87, 0xe5,
            ],
        ),
        (15.2, &[0x50, 0x51, 0x4f]),
        (18.5, &[0x53, 0x54, 0x55, 0x56]),
        (18.5, &[0x5f, 0x60, 0x61, 0x57]),
        (18.5, &[0x5c, 0x5d, 0x5e, 0x58]),
        (18.5, &[0x59, 0x5a, 0x5b, 0x63]),
    ];
    let row = ROWS
        .iter()
        .find_map(|(x, keys)| Some(x + keys.iter().position(|&k| k == usage)? as f64));
    let x = row.unwrap_or(match usage {
        0xe0 => 0.0,
        0xe3 => 1.3,
        0xe2 => 2.6,
        0x2c => 6.3,
        0xe6 => 10.0,
        0xe7 => 11.3,
        0xe4 => 13.8,
        0x52 => 16.2,
        0x62 => 19.0,
        // Fn, menu and keys only some keyboards have.
        _ => 12.6,
    });
    x / 21.5
}
/// The keys an Apex has lights for.
fn apex_keys() -> Vec<u8> {
    let main = (0x04..=0x30).chain(0x32..=0x52).chain([0x64]);
    let rest = (0xe0..=0xe7).chain([0xf0, 0x31]).chain(0x87..=0x8b);
    main.chain(rest).chain(0x53..=0x63).chain([0xfb]).collect()
}
/// Bytes padded with zeros to the length the device takes.
fn padded(bytes: &[u8], length: usize) -> Vec<u8> {
    let mut p = bytes.to_vec();
    p.resize(length, 0);
    p
}
fn razer(id: u8, size: u8, class: u8, command: u8, args: &[u8]) -> Packet {
    let mut p = padded(&[0, 0, id, 0, 0, 0, size, class, command], 91);
    p[9..9 + args.len()].copy_from_slice(args);
    p[89] = p[3..89].iter().fold(0, |a, b| a ^ b);
    Feature(p)
}
/// Evenly from left to right.
pub fn spread(n: usize) -> Vec<f64> {
    let last = n.saturating_sub(1).max(1) as f64;
    (0..n).map(|i| i as f64 / last).collect()
}
impl Lamp {
    /// Interface and usage page of the collections that take the packets. None for Razer: there it's
    /// the one with 91-byte feature reports.
    pub fn place(&self) -> Option<&'static [(i32, u16)]> {
        Some(match self {
            Lamp::Razer { .. } | Lamp::Logitech => return None,
            Lamp::Corsair { .. } => &[(1, 0xff42)],
            Lamp::Apex { direct: 0x61, .. } => &[(3, 0xffc0)],
            Lamp::Apex { .. } => &[(1, ANY)],
            Lamp::ApexTenZones | Lamp::Rival3 => &[(3, ANY)],
            Lamp::ApexEightZones => &[(1, 0xffc0)],
            Lamp::Aerox | Lamp::AeroxWireless | Lamp::AeroxWirelessCable | Lamp::Rival3Wireless => {
                &[(3, 0xffc0)]
            }
            Lamp::Rival5 => &[(0, 0xffc0)],
            Lamp::Rival100 | Lamp::Rival300 | Lamp::Rival600 | Lamp::Rival700 | Lamp::Sensei => {
                &[(0, ANY)]
            }
            Lamp::Origins | Lamp::Elite2 | Lamp::Origins60 | Lamp::Haste => {
                &[(3, 0xff90), (0, 0xff90)]
            }
            Lamp::FpsPro | Lamp::Raid | Lamp::Surge => &[(1, 0xff01)],
            Lamp::Dart => &[(2, 0xff00), (1, 0xff13)],
        })
    }
    /// Where each LED is, from 0 at the left to 1 at the right.
    pub fn leds(&self) -> Vec<f64> {
        match *self {
            Lamp::Razer { rows, cols, .. } => spread(cols.into()).repeat(rows.into()),
            // Keyboards number their LEDs like the keys, except for the modifiers.
            Lamp::Corsair { leds, .. } if leds > 100 => (0..leds)
                .map(|i| match i {
                    105..=112 => key_x(i as u8 - 105 + 0xe0),
                    0..=104 => key_x(i as u8),
                    _ => 0.5,
                })
                .collect(),
            Lamp::Corsair { leds, .. } => spread(leds),
            Lamp::Apex { .. } => apex_keys().into_iter().map(key_x).collect(),
            Lamp::ApexTenZones | Lamp::Rival5 => spread(10),
            Lamp::ApexEightZones | Lamp::Rival600 => spread(8),
            Lamp::Aerox | Lamp::AeroxWireless | Lamp::AeroxWirelessCable => spread(3),
            Lamp::Rival3 => spread(4),
            Lamp::Rival300 | Lamp::Rival700 | Lamp::Sensei | Lamp::Raid => spread(2),
            Lamp::Rival100 | Lamp::Rival3Wireless | Lamp::Haste | Lamp::FpsPro | Lamp::Dart => {
                vec![0.5]
            }
            // Numbered down the columns, left to right. The Elite 2's light bar comes last.
            Lamp::Origins => (0..144).map(|i| (i as f64 / 125.0).min(1.0)).collect(),
            Lamp::Elite2 => (0..126)
                .map(|i| i as f64 / 125.0)
                .chain(spread(18))
                .collect(),
            Lamp::Origins60 => (0..80)
                .map(|i| {
                    let row = [58, 44, 30, 16, 1, 0].into_iter().find(|&r| r <= i);
                    ((i - row.unwrap_or(0)) as f64 / 14.0).min(1.0)
                })
                .collect(),
            // A ring, then the logo.
            Lamp::Surge => (0..32)
                .map(|i| 1.0 - (i as f64 / 16.0 - 1.0).abs())
                .chain([0.5])
                .collect(),
            Lamp::Logitech => vec![],
        }
    }
    /// Milliseconds until unchanged colors have to be sent again.
    pub fn keep(&self) -> u64 {
        match self {
            Lamp::Origins | Lamp::Elite2 | Lamp::Origins60 | Lamp::Haste => 500,
            Lamp::FpsPro | Lamp::Raid | Lamp::Surge => 500,
            _ => 20_000,
        }
    }
    /// This Apex, once it turned out to have the newer firmware.
    pub fn newer(self) -> Self {
        match self {
            Lamp::Apex { length, .. } => Lamp::Apex {
                direct: 0x40,
                length,
                start: Start::Always,
            },
            other => other,
        }
    }
    fn corsair(&self, bytes: &[u8]) -> Packet {
        let (size, first) = match self {
            Lamp::Corsair {
                kind: Corsair::K57,
                size,
                ..
            } => (*size, 0x80),
            Lamp::Corsair { size, .. } => (*size, 8),
            _ => (65, 8),
        };
        Write(padded(&[&[0, first], bytes].concat(), size))
    }
    /// Asks a Corsair whether it takes colors per LED: its answer's third byte is 0 then.
    pub fn corsair_question(&self) -> [Packet; 2] {
        [self.corsair(&[0x0d, 0, 0x22]), self.corsair(&[5, 1, 0])]
    }
    /// Hands the lights to the app.
    pub fn start(&self) -> Vec<Packet> {
        match self {
            Lamp::Corsair { register, .. } => {
                vec![self.corsair(&[1, 3, 0, 2]), self.corsair(&[2, *register])]
            }
            Lamp::Apex {
                start: Start::Always,
                ..
            } => vec![Feature(padded(&[0, 0x4b], 65))],
            Lamp::ApexTenZones => vec![Write(padded(&[0, 0x0a, 0, 100], 33))],
            Lamp::ApexEightZones => vec![Write(padded(&[0, 0x23, 0x10], 65))],
            Lamp::Aerox => vec![
                Feature(padded(&[0, 0x2d], 65)),
                Write(padded(&[0, 0x23, 100], 65)),
            ],
            Lamp::AeroxWireless => vec![
                Feature(padded(&[0, 0x2d], 64)),
                Write(padded(&[0, 0x63, 10], 64)),
            ],
            Lamp::AeroxWirelessCable | Lamp::Rival3Wireless => vec![
                Feature(padded(&[0, 0x2d], 64)),
                Write(padded(&[0, 0x23, 10], 64)),
            ],
            Lamp::Rival5 => vec![Feature(padded(&[0, 0x23, 100], 64))],
            // A steady light instead of breathing.
            Lamp::Rival100 => vec![Write(padded(&[0, 7, 0, 1], 10))],
            Lamp::Rival300 => [1, 2]
                .map(|zone| Write(padded(&[0, 7, zone, 1], 10)))
                .to_vec(),
            _ => vec![],
        }
    }
    /// Gives the lights back to the device.
    pub fn stop(&self) -> Vec<Packet> {
        match self {
            Lamp::Corsair { .. } => vec![self.corsair(&[1, 3, 0, 1])],
            Lamp::Apex { start, .. } => {
                let own = if *start == Start::Always { 0x41 } else { 0x3b };
                vec![Write(padded(&[0, own], 65))]
            }
            _ => vec![],
        }
    }
    /// Shows a color on each LED. The mode is how a Corsair wants them: 1 or 0x22.
    pub fn paint(&self, mode: u8, colors: &[Rgb]) -> Vec<Packet> {
        let flat = || colors.concat();
        // One packet per zone, made from its number and color.
        let zones = |f: &dyn Fn(u8, Rgb) -> Packet| -> Vec<Packet> {
            (0..).zip(colors).map(|(i, &c)| f(i, c)).collect()
        };
        // HyperX: an announcement, then 16 LEDs in each packet.
        let hyperx = |packets: usize, count: u8| {
            let mut all = vec![Feature(padded(&[0, 4, 0xf2, 0, 0, 0, 0, 0, 0, count], 65))];
            all.extend((0..packets).map(|i| {
                let leds = colors.iter().skip(i * 16).take(16);
                let leds = leds.flat_map(|[r, g, b]| [0x81, *r, *g, *b]);
                Feature(padded(&[0].into_iter().chain(leds).collect::<Vec<_>>(), 65))
            }));
            all
        };
        match *self {
            Lamp::Razer {
                matrix, id, cols, ..
            } => {
                let last = cols - 1;
                let mut all = vec![];
                for (row, leds) in (0..).zip(colors.chunks(cols.into())) {
                    let leds = leds.concat();
                    let n = leds.len() as u8;
                    all.push(match matrix {
                        Matrix::Extended => razer(
                            id,
                            5 + n,
                            15,
                            3,
                            &[&[0, 0, row, 0, last], &leds[..]].concat(),
                        ),
                        Matrix::Standard => razer(
                            id,
                            4 + n,
                            3,
                            0x0b,
                            &[&[0xff, row, 0, last], &leds[..]].concat(),
                        ),
                        Matrix::Linear => {
                            razer(id, 0x32, 3, 0x0c, &[&[0, last], &leds[..]].concat())
                        }
                    });
                    all.push(Pause(1));
                }
                all.push(match matrix {
                    Matrix::Extended => razer(id, 0x0c, 15, 2, &[0, 0, 8]),
                    _ => razer(id, 2, 3, 0x0a, &[5, 0]),
                });
                all
            }
            Lamp::Corsair { size, kind, .. } => {
                let per_led = kind == Corsair::Fixed || kind == Corsair::New && mode != 1;
                let data = if per_led {
                    [&[0x12, 0], &flat()[..]].concat()
                } else {
                    let channel = |i: usize| colors.iter().map(move |c| c[i]);
                    channel(0).chain(channel(1)).chain(channel(2)).collect()
                };
                let (first, rest) = data.split_at(data.len().min(size - 8));
                let [low, high] = (data.len() as u16).to_le_bytes();
                let mut all = vec![
                    self.corsair(&[0x0d, 1, mode]),
                    self.corsair(&[&[6, 1, low, high, 0, 0], first].concat()),
                    Pause(2),
                ];
                for part in rest.chunks(size - 4) {
                    all.push(self.corsair(&[&[7, 1], part].concat()));
                    all.push(Pause(2));
                }
                all.push(self.corsair(&[5, 1, 0]));
                all
            }
            Lamp::Apex { direct, length, .. } => {
                let mut p = vec![0, direct, colors.len() as u8];
                for (key, [r, g, b]) in apex_keys().into_iter().zip(colors) {
                    p.extend([key, *r, *g, *b]);
                }
                vec![Feature(padded(&p, length))]
            }
            Lamp::ApexTenZones => vec![Write(padded(&[&[0, 0x0b, 0], &flat()[..]].concat(), 33))],
            Lamp::ApexEightZones => {
                vec![Write(padded(&[&[0, 0x21, 0xff], &flat()[..]].concat(), 65))]
            }
            Lamp::Aerox => zones(&|i, color| {
                let mut p = padded(&[0, 0x21, 1 << i], 65);
                p[3 + i as usize * 3..][..3].copy_from_slice(&color);
                Write(p)
            }),
            Lamp::AeroxWireless => {
                zones(&|i, [r, g, b]| Write(padded(&[0, 0x61, 1, i, r, g, b], 64)))
                    .into_iter()
                    .flat_map(|p| [p, Pause(5)])
                    .collect()
            }
            Lamp::AeroxWirelessCable => {
                zones(&|i, [r, g, b]| Write(padded(&[0, 0x21, 1, i, r, g, b], 64)))
            }
            Lamp::Rival3 => zones(&|i, [r, g, b]| Write(vec![0, 5, 0, i + 1, r, g, b, 100])),
            Lamp::Rival3Wireless => {
                zones(&|_, [r, g, b]| Write(padded(&[0, 0x13, 1, r, g, b], 64)))
            }
            Lamp::Rival5 => {
                vec![Feature(padded(
                    &[&[0, 0x21, 0xff, 3], &flat()[..]].concat(),
                    64,
                ))]
            }
            Lamp::Rival100 => zones(&|_, [r, g, b]| Write(padded(&[0, 5, 0, r, g, b], 10))),
            Lamp::Rival300 => zones(&|i, [r, g, b]| Write(padded(&[0, 8, i + 1, r, g, b], 10))),
            Lamp::Rival600 => zones(&|i, [r, g, b]| Write(vec![0, 0x1c, 0x27, 0, 1 << i, r, g, b])),
            Lamp::Rival700 => zones(&|i, [r, g, b]| {
                let mut p = padded(&[0, 5, 0, i, r, g, b], 579);
                p[12] = i;
                p[13] = 1;
                Feature(p)
            }),
            Lamp::Sensei => zones(&|i, [r, g, b]| {
                let mut p = padded(&[0, 0x5b, 0, i], 66);
                p[0x14] = 1; // steady
                p[0x1c] = 1; // one color
                p[0x1d..0x23].copy_from_slice(&[r, g, b, r, g, b]);
                Write(p)
            }),
            Lamp::Origins => hyperx(9, 9),
            Lamp::Elite2 => hyperx(9, 0),
            Lamp::Origins60 => hyperx(5, 5),
            Lamp::Haste => {
                zones(&|_, [r, g, b]| Feature(padded(&[0, 0x81, r, g, b, 0, 0, 0, 2], 65)))
                    .into_iter()
                    .flat_map(|color| [Feature(padded(&[0, 4, 0xf2, 0, 0, 0, 0, 0, 2], 65)), color])
                    .collect()
            }
            Lamp::FpsPro | Lamp::Raid => {
                let mut p = padded(&[&[7, 10], &flat()[..]].concat(), 264);
                p[8] = 0xa0;
                vec![Feature(p)]
            }
            Lamp::Surge => {
                let mut p = padded(&[7, 0x14, 0, 0xa0], 264);
                for (i, color) in colors.iter().take(32).enumerate() {
                    for (channel, value) in color.iter().enumerate() {
                        p[8 + channel * 32 + i] = *value;
                    }
                }
                p[0x6c..0x6f].copy_from_slice(&colors[32]);
                vec![Feature(p)]
            }
            Lamp::Dart => zones(&|_, [r, g, b]| {
                Write(padded(&[0, 0xd2, 0x20, 0, 8, r, g, b, r, g, b, 100, 0], 65))
            }),
            Lamp::Logitech => vec![],
        }
    }
}
/// Any vendor page.
pub const ANY: u16 = 0;

/// What to send for a battery level, and how to read the answers.
pub struct Question {
    /// The collection to ask, as in Lamp::place.
    pub place: Option<(i32, u16)>,
    pub steps: Vec<Packet>,
    /// How each answer begins. Others are something the device sent on its own.
    pub begins: &'static [u8],
    pub read: fn(&[&[u8]]) -> Option<Level>,
}
/// A number of bars out of 4 or 8 as percent.
fn bars(value: u8, most: u8) -> u8 {
    (value.min(most) as u16 * 100 / most as u16) as u8
}
impl Battery {
    /// Battery::Logitech has none here; see devices/logitech.rs.
    pub fn question(self) -> Question {
        let ask = |place, steps: &[&[u8]], length, begins, read| Question {
            place: Some(place),
            steps: steps.iter().map(|s| Write(padded(s, length))).collect(),
            begins,
            read,
        };
        const STATUS: &[u8] = &[0, 0xb0];
        let nova = |read| ask((3, 0xffc0), &[STATUS], 64, &[0xb0], read);
        match self {
            Battery::Logitech => ask((-1, ANY), &[], 0, &[], |_| None),
            Battery::Razer(id) => Question {
                place: None,
                steps: vec![razer(id, 2, 7, 0x80, &[]), razer(id, 2, 7, 0x84, &[])],
                begins: &[],
                read: |r| {
                    let value = |r: &[u8], command| {
                        (r.len() > 10 && r[1] == 2 && r[7..9] == [7, command]).then(|| r[10])
                    };
                    let level = value(r.first()?, 0x80)? as u16 * 100 / 255;
                    let cable = r.get(1).and_then(|r| value(r, 0x84));
                    Some((level as u8, cable == Some(1)))
                },
            },
            Battery::Cloud2 => ask(
                (-1, 0xff90),
                &[&[6, 0xff, 0xbb, 2], &[6, 0xff, 0xbb, 3]],
                52,
                &[6, 0xff, 0xbb],
                |r| {
                    let value = |r: &[u8], command, at: usize| {
                        (r.get(3) == Some(&command)).then(|| r.get(at).copied())?
                    };
                    let cable = value(r.get(1)?, 3, 4)?;
                    Some((value(r[0], 2, 7)?, cable == 1))
                },
            ),
            Battery::Cloud3s => ask(
                (3, 0x01c0),
                &[
                    &[12, 2, 3, 1, 0, 2],
                    &[12, 2, 3, 1, 0, 6],
                    &[12, 2, 3, 1, 0, 0x48],
                ],
                64,
                &[12],
                |r| {
                    let value = |i: usize| r.get(i)?.get(6).copied();
                    (value(0)? == 2).then_some((value(1)?, value(2)? == 1))
                },
            ),
            Battery::CloudAlpha => ask(
                (-1, ANY),
                &[&[0x21, 0xbb, 3], &[0x21, 0xbb, 12], &[0x21, 0xbb, 11]],
                31,
                &[],
                |r| {
                    let value = |i: usize| r.get(i)?.get(3).copied();
                    (value(0)? != 1).then_some((value(2)?, value(1)? == 1))
                },
            ),
            Battery::CloudFlight => ask((-1, ANY), &[&[0x21, 0xff, 5]], 20, &[], |r| {
                let r = r.first()?;
                if ![15, 20].contains(&r.len()) {
                    return None;
                }
                // It tells its voltage. Straight lines between points of a measured curve.
                let volts = u16::from_be_bytes([r[3], r[4]]);
                let level = between(
                    volts,
                    &[
                        (3300, 0),
                        (3650, 5),
                        (3740, 20),
                        (3800, 40),
                        (3880, 70),
                        (3975, 100),
                    ],
                );
                (volts <= 0x100b).then_some((level, false))
            }),
            Battery::Arctis1 => ask((3, 0xff43), &[&[6, 0x12]], 31, &[], |r| {
                let r = r.first()?;
                (*r.get(2)? != 1).then_some((*r.get(3)?, false))
            }),
            Battery::Arctis7 => ask((5, 0xff43), &[&[6, 0x18]], 31, &[], |r| {
                Some((*r.first()?.get(2)?, false))
            }),
            Battery::Arctis7Plus => nova(|r| {
                let r = r.first()?;
                (*r.get(1)? != 1).then_some((bars(*r.get(2)?, 4), *r.get(3)? == 1))
            }),
            Battery::Arctis9 => ask((0, ANY), &[&[0, 0x20]], 31, &[], |r| {
                let r = r.first()?;
                let level = r.get(3)?.saturating_sub(0x64);
                Some((bars(level, 0x9a - 0x64), *r.get(4)? == 1))
            }),
            Battery::ArctisPro => ask((0, ANY), &[&[0x41, 0xaa], &[0x40, 0xaa]], 31, &[], |r| {
                (*r.first()?.first()? != 2).then_some((bars(*r.get(1)?.first()?, 4), false))
            }),
            Battery::Nova5 => nova(|r| {
                let r = r.first()?;
                (*r.get(1)? != 2).then_some((*r.get(3)?, *r.get(4)? == 1))
            }),
            Battery::Nova7 => nova(|r| {
                let r = r.first()?;
                let state = *r.get(3)?;
                (state != 0).then_some((bars(r[2], 4), state < 3))
            }),
            Battery::Nova7Gen2 => nova(|r| {
                let r = r.first()?;
                let state = *r.get(3)?;
                (state != 0).then_some((r[2], state < 3))
            }),
            Battery::NovaPro => ask((4, ANY), &[&[6, 0xb0]], 31, &[], |r| {
                let r = r.first()?;
                let state = *r.get(15)?;
                (state != 1).then_some((bars(r[6], 8), state == 2))
            }),
            Battery::Void => ask((-1, 0xffc5), &[&[0xc9, 0x64]], 2, &[0x64], |r| {
                let r = r.first()?;
                let state = *r.get(4)?;
                // The top bit says that the microphone is up.
                (state != 0).then_some((r[2] & 0x7f, state == 4 || state == 5))
            }),
            Battery::Virtuoso => ask(
                (-1, 0xff42),
                &[&[2, 9, 2, 15], &[2, 9, 2, 16]],
                64,
                &[1],
                |r| {
                    let value = |i: usize| {
                        let r = r.get(i)?;
                        (r.len() > 5 && r[2..4] == [2, 0]).then(|| u16::from_le_bytes([r[4], r[5]]))
                    };
                    Some(((value(0)? / 10).min(255) as u8, value(1) == Some(1)))
                },
            ),
        }
    }
}
/// The percentage for a voltage, from points of a curve in rising order.
pub fn between(value: u16, curve: &[(u16, u8)]) -> u8 {
    let value = value.clamp(curve[0].0, curve[curve.len() - 1].0) as f64;
    for pair in curve.windows(2) {
        let [(a, x), (b, y)] = [pair[0], pair[1]].map(|(a, x)| (a as f64, x as f64));
        if value <= b {
            return (x + (y - x) * (value - a) / (b - a)).round() as u8;
        }
    }
    100
}

#[cfg(test)]
mod tests {
    use super::*;
    const RED: Rgb = [255, 0, 0];
    const SEA: Rgb = [1, 2, 3];

    #[test]
    fn razer_frames() {
        let kit = |matrix, rows, cols| Lamp::Razer {
            matrix,
            id: 0x1f,
            rows,
            cols,
        };
        let sent = kit(Matrix::Extended, 2, 2).paint(0, &[RED, SEA, SEA, RED]);
        let [Feature(first), Pause(1), Feature(second), Pause(1), Feature(show)] = &sent[..] else {
            panic!("{sent:?}")
        };
        assert_eq!(first.len(), 91);
        assert_eq!(first[..9], [0, 0, 0x1f, 0, 0, 0, 11, 0x0f, 3]);
        assert_eq!(first[9..20], [0, 0, 0, 0, 1, 255, 0, 0, 1, 2, 3]);
        assert_eq!(second[9..20], [0, 0, 1, 0, 1, 1, 2, 3, 255, 0, 0]);
        assert_eq!(show[6..15], [0x0c, 0x0f, 2, 0, 0, 8, 0, 0, 0]);
        // The check byte covers everything between the header and itself.
        for p in [first, second, show] {
            assert_eq!(p[3..89].iter().fold(0, |a, b| a ^ b), p[89]);
        }
        let sent = kit(Matrix::Standard, 1, 1).paint(0, &[SEA]);
        let [Feature(row), _, Feature(show)] = &sent[..] else {
            panic!("{sent:?}")
        };
        assert_eq!(row[6..16], [7, 3, 0x0b, 0xff, 0, 0, 0, 1, 2, 3]);
        assert_eq!(show[6..11], [2, 3, 0x0a, 5, 0]);
        let sent = kit(Matrix::Linear, 1, 2).paint(0, &[RED, SEA]);
        let Feature(row) = &sent[0] else { panic!() };
        assert_eq!(row[6..17], [0x32, 3, 0x0c, 0, 1, 255, 0, 0, 1, 2, 3]);
    }
    #[test]
    fn corsair_frames() {
        let kit = |leds, kind| Lamp::Corsair {
            leds,
            size: 65,
            register: 0x5f,
            kind,
        };
        let bytes = |p: &Packet| match p {
            Write(b) => b.clone(),
            p => panic!("{p:?}"),
        };
        // Reds, greens, blues.
        let sent = kit(2, Corsair::Old).paint(1, &[RED, SEA]);
        assert_eq!(bytes(&sent[0])[..5], [0, 8, 0x0d, 1, 1]);
        let block = bytes(&sent[1]);
        assert_eq!(block.len(), 65);
        assert_eq!(block[..14], [0, 8, 6, 1, 6, 0, 0, 0, 255, 1, 0, 2, 0, 3]);
        assert_eq!(bytes(sent.last().unwrap())[..5], [0, 8, 5, 1, 0]);
        // One LED after the other, in as many packets as it takes.
        let sent = kit(30, Corsair::Fixed).paint(0x22, &[SEA; 30]);
        let block = bytes(&sent[1]);
        assert_eq!(block[..13], [0, 8, 6, 1, 92, 0, 0, 0, 0x12, 0, 1, 2, 3]);
        let rest = sent.iter().find_map(|p| match p {
            Write(b) if b[2] == 7 => Some(b.clone()),
            _ => None,
        });
        // 57 of the 92 bytes were in the first packet.
        let rest = rest.unwrap();
        assert_eq!(rest[..6], [0, 8, 7, 1, 2, 3]);
        assert_eq!(rest[4 + 34..4 + 37], [3, 0, 0]);
        let k57 = kit(2, Corsair::K57);
        assert_eq!(bytes(&k57.start()[0])[..6], [0, 0x80, 1, 3, 0, 2]);
        assert_eq!(bytes(&k57.start()[1])[..4], [0, 0x80, 2, 0x5f]);
        // Its own lights come back.
        assert_eq!(bytes(&k57.stop()[0])[..6], [0, 0x80, 1, 3, 0, 1]);
    }
    #[test]
    fn steelseries_frames() {
        let apex = Lamp::Apex {
            direct: 0x40,
            length: 643,
            start: Start::Always,
        };
        let n = apex.leds().len();
        let sent = apex.paint(0, &vec![SEA; n]);
        let [Feature(p)] = &sent[..] else { panic!() };
        assert_eq!((p.len(), p[1], p[2] as usize), (643, 0x40, n));
        assert_eq!(p[3..11], [4, 1, 2, 3, 5, 1, 2, 3]);
        let first = |l: Lamp, n: usize| match &l.paint(0, &vec![SEA; n])[..] {
            [Write(p), ..] | [Feature(p), ..] => p.clone(),
            p => panic!("{p:?}"),
        };
        assert_eq!(first(Lamp::Aerox, 3)[..7], [0, 0x21, 1, 1, 2, 3, 0]);
        let Write(rear) = &Lamp::Aerox.paint(0, &[RED, RED, SEA])[2] else {
            panic!()
        };
        assert_eq!(rear[..13], [0, 0x21, 4, 0, 0, 0, 0, 0, 0, 1, 2, 3, 0]);
        assert_eq!(first(Lamp::AeroxWireless, 3)[..7], [0, 0x61, 1, 0, 1, 2, 3]);
        assert_eq!(
            first(Lamp::AeroxWirelessCable, 3)[..7],
            [0, 0x21, 1, 0, 1, 2, 3]
        );
        assert_eq!(first(Lamp::Rival3, 4), [0, 5, 0, 1, 1, 2, 3, 100]);
        assert_eq!(first(Lamp::Rival100, 1)[..6], [0, 5, 0, 1, 2, 3]);
        assert_eq!(first(Lamp::Rival300, 2)[..6], [0, 8, 1, 1, 2, 3]);
        assert_eq!(first(Lamp::Rival5, 10)[..7], [0, 0x21, 0xff, 3, 1, 2, 3]);
        assert_eq!(
            first(Lamp::ApexEightZones, 8)[..6],
            [0, 0x21, 0xff, 1, 2, 3]
        );
        let Write(p) = &Lamp::ApexTenZones.paint(0, &[SEA; 10])[0] else {
            panic!()
        };
        assert_eq!(p[..7], [0, 0x0b, 0, 1, 2, 3, 1]);
    }
    #[test]
    fn hyperx_frames() {
        let feature = |p: &Packet| match p {
            Feature(b) => b.clone(),
            p => panic!("{p:?}"),
        };
        let sent = Lamp::Origins60.paint(0, &vec![SEA; Lamp::Origins60.leds().len()]);
        assert_eq!(sent.len(), 6);
        assert_eq!(feature(&sent[0])[..10], [0, 4, 0xf2, 0, 0, 0, 0, 0, 0, 5]);
        assert_eq!(feature(&sent[1])[..9], [0, 0x81, 1, 2, 3, 0x81, 1, 2, 3]);
        assert_eq!(Lamp::Origins.paint(0, &vec![SEA; 144]).len(), 10);
        assert_eq!(feature(&Lamp::Origins.paint(0, &vec![SEA; 144])[0])[9], 9);
        assert_eq!(feature(&Lamp::Elite2.paint(0, &vec![SEA; 144])[0])[9], 0);
        let sent = Lamp::Surge.paint(0, &[SEA; 33]);
        let p = feature(&sent[0]);
        assert_eq!((p.len(), &p[..4]), (264, &[7, 0x14, 0, 0xa0][..]));
        assert_eq!(
            (p[8], p[0x28], p[0x48], &p[0x6c..0x6f]),
            (1, 2, 3, &SEA[..])
        );
        assert_eq!(
            feature(&Lamp::FpsPro.paint(0, &[SEA])[0])[..9],
            [7, 10, 1, 2, 3, 0, 0, 0, 0xa0]
        );
    }
    #[test]
    fn leds_run_left_to_right() {
        for lamp in [
            Lamp::Origins60,
            Lamp::Rival5,
            Lamp::Corsair {
                leds: 123,
                size: 65,
                register: 0x5f,
                kind: Corsair::Old,
            },
        ] {
            assert!(
                lamp.leds().iter().all(|x| (0.0..=1.0).contains(x)),
                "{lamp:?}"
            );
        }
        // Escape, G, the Enter key and the number pad's.
        let xs = [0x29, 0x0a, 0x28, 0x58].map(key_x);
        assert!(xs.is_sorted(), "{xs:?}");
        assert_eq!(key_x(0x29), 0.0);
        let razer = Lamp::Razer {
            matrix: Matrix::Extended,
            id: 1,
            rows: 2,
            cols: 3,
        };
        assert_eq!(razer.leds(), [0.0, 0.5, 1.0, 0.0, 0.5, 1.0]);
    }
    #[test]
    fn battery_replies() {
        let ask = |b: Battery, replies: &[&[u8]]| (b.question().read)(replies);
        let q = Battery::Razer(0x1f).question();
        let Feature(p) = &q.steps[0] else { panic!() };
        assert_eq!(p[..9], [0, 0, 0x1f, 0, 0, 0, 2, 7, 0x80]);
        let mut level = vec![0; 91];
        level[1] = 2;
        level[7..11].copy_from_slice(&[7, 0x80, 0, 255]);
        let mut cable = level.clone();
        cable[8..11].copy_from_slice(&[0x84, 0, 1]);
        assert_eq!(
            ask(Battery::Razer(0x1f), &[&level, &cable]),
            Some((100, true))
        );
        // Another program's answer, or a mouse that sleeps.
        assert_eq!(ask(Battery::Razer(0x1f), &[&cable, &cable]), None);
        level[1] = 4;
        assert_eq!(ask(Battery::Razer(0x1f), &[&level, &cable]), None);

        let hyperx = |command: u8, at: usize, value: u8| {
            let mut r = vec![6, 0xff, 0xbb, command];
            r.resize(20, 0);
            r[at] = value;
            r
        };
        let (level, cable) = (hyperx(2, 7, 80), hyperx(3, 4, 0));
        assert_eq!(ask(Battery::Cloud2, &[&level, &cable]), Some((80, false)));
        assert_eq!(ask(Battery::Cloud2, &[&cable, &cable]), None);
        // Bars, off, and percent.
        assert_eq!(ask(Battery::Nova7, &[&[0xb0, 0, 3, 3]]), Some((75, false)));
        assert_eq!(ask(Battery::Nova7, &[&[0xb0, 0, 3, 0]]), None);
        assert_eq!(
            ask(Battery::Nova7Gen2, &[&[0xb0, 0, 62, 1]]),
            Some((62, true))
        );
        assert_eq!(
            ask(Battery::Nova5, &[&[0xb0, 3, 0, 55, 1]]),
            Some((55, true))
        );
        assert_eq!(ask(Battery::Nova5, &[&[0xb0, 2, 0, 55, 1]]), None);
        assert_eq!(
            ask(Battery::Arctis9, &[&[0, 0, 0, 0x9a, 0]]),
            Some((100, false))
        );
        // The top bit says the microphone is up.
        assert_eq!(
            ask(Battery::Void, &[&[0x64, 0, 0x80 | 40, 0, 1]]),
            Some((40, false))
        );
        assert_eq!(ask(Battery::Void, &[&[0x64, 0, 40, 0, 0]]), None);
        assert_eq!(
            ask(
                Battery::Virtuoso,
                &[&[1, 1, 2, 0, 0xee, 2, 0, 0], &[1, 1, 2, 0, 1, 0, 0, 0]]
            ),
            Some((75, true))
        );
        // A reply that is too short is no answer.
        assert_eq!(ask(Battery::Nova7, &[&[0xb0]]), None);
        assert_eq!(ask(Battery::Nova7, &[]), None);
    }
}
