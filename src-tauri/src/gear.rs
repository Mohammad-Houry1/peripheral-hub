//! The packets that light mousepads, fans, coolers and the keyboards and mice of more brands. Like
//! those in peripherals.rs they only show colors and never save them: don't add a command that does.
use crate::gpu::{Effect, Look};
use crate::peripherals::{key_x, padded, spread, Packet, Packet::*, Rgb, ANY};
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gear {
    /// SteelSeries QcK Prism.
    QckPrism,
    HyperxPad,
    AsusPad,
    AsusStand,
    /// Corsair's older pads and headset stand. `control`: 4 for a pad, 3 for the stand.
    CorsairPad {
        leds: u8,
        control: u8,
    },
    BloodyPad,
    BloodyMouse,
    BloodyKeys,
    AorusM2,
    /// Roccat mice with this many lights.
    Roccat(u8),
    RoccatBurstAir,
    RoccatAimo,
    RoccatXp,
    RoccatProAir,
    RoccatHorde,
    RoccatPad,
    /// Cooler Master mice with this many lights.
    Mm(u8),
    #[serde(rename = "mm712")]
    Mm712,
    /// The MasterKeys keyboards.
    MasterKeys,
    /// Newer Cooler Master keyboards: which effect takes the app's colors, and what comes before.
    CoolerMaster {
        effect: u8,
        #[serde(default)]
        profile: u8,
        #[serde(default)]
        wake: bool,
        #[serde(default)]
        custom: bool,
    },
    Ducky(u8),
    /// Fnatic.
    Streak(u8),
    #[serde(rename = "streak65")]
    Streak65,
    /// Corsair's hubs before iCUE Link.
    LightingNode {
        channels: u8,
    },
    /// NZXT, with this many LEDs at most on each channel.
    Hue2 {
        channels: u8,
        leds: u8,
    },
    /// Lian Li's hubs. Infinity fans take two channels each.
    UniHub {
        infinity: bool,
    },
    /// Thermaltake.
    Riing,
    RiingQuad,
    RiingTrio,
    WraithPrism,
    /// NZXT's Kraken X2 and M2 coolers: the logo, then the ring.
    NzxtKraken,
    /// NZXT's first Smart Device.
    Hue1,
    /// Lian Li's first two USB hubs, with four fans on each channel.
    UniHubSl,
    UniHubAl,
    /// Keychron, one color for the whole keyboard: they speak VIA's protocol.
    Via,
    /// Redragon and others on EVision's boards. These and the mice below keep every change, so they
    /// play their own effects; see `play`.
    Evision,
    RedragonMouse,
}

/// Report number 0 and 64 bytes.
fn usual(bytes: &[u8]) -> Packet {
    Write(padded(bytes, 65))
}
/// The LEDs of the AMD Wraith Prism: logo, fan, then the ring.
const PRISM: [u8; 17] = [0, 1, 8, 7, 6, 5, 4, 3, 2, 16, 15, 14, 13, 12, 11, 10, 9];

impl Gear {
    /// See Lamp::place.
    pub fn place(&self) -> &'static [(i32, u16)] {
        match self {
            Gear::QckPrism | Gear::AsusStand => &[(0, ANY)],
            Gear::HyperxPad => &[(1, 0xff90), (0, ANY)],
            Gear::AsusPad => &[(-1, 0xff06)],
            Gear::CorsairPad { .. } => &[(-1, 0xffc2)],
            Gear::BloodyPad => &[(2, 0xfff2)],
            Gear::BloodyMouse => &[(2, 0xff33)],
            Gear::BloodyKeys => &[(2, 0xff52)],
            Gear::AorusM2 | Gear::Roccat(_) | Gear::RoccatXp => &[(3, 0xff01)],
            Gear::RoccatBurstAir => &[(0, 1)],
            Gear::RoccatAimo => &[(0, 0x0b)],
            Gear::RoccatProAir => &[(2, 0xff00), (1, 0xff13)],
            Gear::RoccatHorde => &[(1, 0x0b)],
            Gear::RoccatPad => &[(0, 0xff01)],
            Gear::Mm712 => &[(3, 0xff0a)],
            Gear::Mm(_) | Gear::MasterKeys | Gear::CoolerMaster { .. } | Gear::WraithPrism => {
                &[(1, 0xff00)]
            }
            Gear::Ducky(_) | Gear::Streak(_) | Gear::Streak65 => &[(1, ANY)],
            Gear::UniHub { .. } | Gear::UniHubSl | Gear::UniHubAl => &[(1, 0xff72)],
            Gear::LightingNode { .. } | Gear::Hue2 { .. } => &[(0, ANY)],
            Gear::Riing | Gear::RiingQuad | Gear::RiingTrio => &[(0, ANY)],
            Gear::NzxtKraken | Gear::Hue1 => &[(0, ANY)],
            Gear::Via => &[(-1, 0xff60)],
            Gear::Evision => &[(1, 0xff1c)],
            Gear::RedragonMouse => &[(2, 0xffa0)],
        }
    }
    /// See Lamp::leds. Hubs don't say how long their fans and strips are, so they get the most they
    /// take, and what isn't there ignores it.
    pub fn leds(&self) -> Vec<f64> {
        let chains = |n: u8, leds: usize| spread(leds).repeat(n.into());
        // Keyboards that number their LEDs down the columns.
        let columns = |n: usize, last: f64| (0..n).map(|i| (i as f64 / last).min(1.0)).collect();
        match *self {
            Gear::QckPrism => spread(2),
            Gear::HyperxPad => spread(32),
            Gear::AsusPad => spread(15),
            Gear::AsusStand => spread(18),
            Gear::CorsairPad { leds, .. } => spread(leds.into()),
            Gear::BloodyPad => spread(10),
            Gear::BloodyMouse => vec![0.5; 15],
            Gear::BloodyKeys => (0x04..=0x31)
                .chain(0x33..=0x63)
                .chain(0xe0..=0xe7)
                .chain([0x65])
                .map(key_x)
                .collect(),
            Gear::Roccat(n) | Gear::Mm(n) => vec![0.5; n.into()],
            Gear::RoccatBurstAir => vec![0.5; 4],
            Gear::RoccatAimo => vec![0.5; 11],
            Gear::RoccatXp => vec![0.5; 20],
            Gear::RoccatHorde => spread(6),
            Gear::RoccatPad => spread(2),
            Gear::RoccatProAir | Gear::AorusM2 | Gear::Mm712 | Gear::Streak65 => vec![0.5],
            Gear::MasterKeys => columns(128, 118.0),
            Gear::CoolerMaster { .. } => columns(193, 160.0),
            Gear::Ducky(n) => columns(n.into(), n as f64 - 1.0),
            // ponytail: rows of about 21 keys, the real places if someone with one sees it matter
            Gear::Streak(n) => (0..n).map(|i| (i % 21) as f64 / 20.0).collect(),
            Gear::LightingNode { channels } => chains(channels, 150),
            Gear::Hue2 { channels, leds } => chains(channels, leds.into()),
            Gear::UniHub { infinity } => chains(if infinity { 8 } else { 4 }, 96),
            Gear::Riing => chains(5, 20),
            Gear::RiingQuad | Gear::RiingTrio => chains(5, 54),
            Gear::WraithPrism => [0.5, 0.5]
                .into_iter()
                .chain((0..15).map(|i| 1.0 - (i as f64 / 7.5 - 1.0).abs()))
                .collect(),
            Gear::NzxtKraken => [0.5]
                .into_iter()
                .chain((0..8).map(|i| 1.0 - (i as f64 / 4.0 - 1.0).abs()))
                .collect(),
            Gear::Hue1 => spread(40),
            Gear::UniHubSl => chains(4, 4),
            Gear::UniHubAl => [spread(32), spread(48)].concat().repeat(4),
            Gear::Via | Gear::Evision | Gear::RedragonMouse => vec![0.5],
        }
    }
    /// See Lamp::keep.
    pub fn keep(&self) -> u64 {
        match self {
            Gear::HyperxPad => 500,
            Gear::Streak(_) | Gear::Streak65 => 1000,
            Gear::RiingQuad | Gear::RiingTrio => 2500,
            Gear::LightingNode { .. } => 4000,
            _ => 20_000,
        }
    }
    /// Whether its commands take so long that it would hold up other devices.
    pub fn slow(&self) -> bool {
        matches!(
            self,
            Gear::LightingNode { .. }
                | Gear::Hue2 { .. }
                | Gear::UniHub { .. }
                | Gear::Riing
                | Gear::RiingQuad
                | Gear::RiingTrio
                | Gear::NzxtKraken
                | Gear::Hue1
                | Gear::UniHubSl
                | Gear::UniHubAl
        )
    }
    /// How the product name of the only firmware that takes these commands ends.
    pub fn firmware(&self) -> Option<&'static str> {
        match self {
            Gear::UniHubSl => Some("v1.8"),
            Gear::UniHubAl => Some("v1.7"),
            _ => None,
        }
    }
    fn control(&self, app: bool) -> Vec<Packet> {
        let on = app as u8;
        match *self {
            Gear::BloodyPad | Gear::BloodyMouse | Gear::BloodyKeys => {
                let mut all = vec![];
                if app {
                    all.push(Feature(padded(&[7, 3, 6, 1], 64)));
                }
                all.push(Feature(padded(&[7, 3, 6, 0, 0, 0, 0, 0, on], 64)));
                all
            }
            Gear::Roccat(_) | Gear::RoccatAimo | Gear::RoccatXp => {
                vec![Feature(vec![0x0e, 6, 1, on, 0, 255])]
            }
            Gear::LightingNode { channels } => (0..channels)
                .map(|channel| usual(&[0, 0x38, channel, 1 + on]))
                .collect(),
            _ => vec![],
        }
    }
    pub fn start(&self) -> Vec<Packet> {
        match *self {
            Gear::CorsairPad { control, .. } => {
                vec![usual(&[0, 7, 4, 2]), usual(&[0, 7, 5, 2, 0, control])]
            }
            Gear::RoccatHorde => vec![Feature(padded(&[0x13, 8, 1], 8))],
            Gear::Mm(_) => vec![usual(&[0, 0x41, 0x80])],
            Gear::Mm712 => vec![usual(&[0, 0x5a, 0x81, 2])],
            Gear::MasterKeys => vec![usual(&[0, 0x41, 2])],
            Gear::CoolerMaster {
                effect,
                profile,
                wake,
                custom,
            } => {
                let mut all = vec![usual(&[0, 0x41, 5])];
                if wake {
                    let steps: [&[u8]; 6] = [
                        &[0, 0x12],
                        &[0, 0x12, 0x20],
                        &[0, 0x12, 1],
                        &[0, 0x12, 0x22],
                        &[0, 0x42, 0, 0, 0, 1, 0, 0, 1, 1],
                        &[0, 0x43, 0, 0, 0, 1],
                    ];
                    all.extend(steps.map(usual));
                }
                if profile > 0 {
                    all.push(usual(&[0, 0x51, 0, 0, 0, profile]));
                }
                if custom {
                    all.push(usual(&[0, 0x41, 0x80]));
                }
                if effect > 0 {
                    let effect = [0, 0x56, 0x81, 0, 0, 1, 0, 0, 0, effect, 0, 0, 0];
                    all.push(usual(&[&effect[..], &[0xbb; 4]].concat()));
                }
                all
            }
            Gear::Ducky(_) => vec![usual(&[0, 0x41, 1])],
            Gear::Riing => vec![usual(&[0, 0xfe, 0x33])],
            Gear::RiingQuad => vec![Write(padded(&[0, 0xfe, 0x33], 193))],
            Gear::RiingTrio => vec![usual(&[0, 0xfe, 0x33])],
            Gear::WraithPrism => vec![usual(&[0, 0x41, 3])],
            Gear::Hue1 => vec![usual(&[1, 0x5c]), usual(&[1, 0x5d])],
            Gear::UniHubSl => {
                // Four fans on each channel, and the motherboard's own lighting off.
                let steps = (0..4).map(|i| [0xe0, 0x10, 0x32, i << 4 | 4]);
                steps
                    .chain([[0xe0, 0x10, 0x34, 0]])
                    .flat_map(|p| [Write(padded(&p, 11)), Pause(5)])
                    .collect()
            }
            Gear::Via => vec![via(&[7, 3, 2, 1])],
            _ => self.control(true),
        }
    }
    pub fn stop(&self) -> Vec<Packet> {
        match self {
            Gear::CorsairPad { .. } => vec![usual(&[0, 7, 4, 1])],
            Gear::Mm(_) | Gear::MasterKeys | Gear::CoolerMaster { .. } | Gear::Ducky(_) => {
                vec![usual(&[0, 0x41, 0])]
            }
            Gear::Mm712 => vec![usual(&[0, 0x5a, 0x81, 1])],
            Gear::WraithPrism => vec![usual(&[0, 0x41, 0x80])],
            // Its first profile.
            Gear::Streak(_) | Gear::Streak65 => {
                vec![usual(&[0, 4, 2, 0, 0, 0, 0, 0, 4, 1])]
            }
            _ => self.control(false),
        }
    }
    /// See Lamp::paint.
    pub fn paint(&self, colors: &[Rgb]) -> Vec<Packet> {
        let flat = || colors.concat();
        let first = colors.first().copied().unwrap_or_default();
        // The head of a packet, then all colors.
        let after = |head: &[u8], size| padded(&[head, &flat()[..]].concat(), size);
        // What Cooler Master and Ducky keyboards take, in this many parts.
        let parts = |count: u8| {
            let data = padded(&flat(), 40 + (count as usize - 1) * 60);
            let mut head = vec![
                0, 0x56, 0x83, 0, 0, 1, 0, 0, 0, 0x80, 1, 0, 0xc1, 0, 0, 0, 0,
            ];
            head.extend([255, 255, 255, 255, 0, 0, 0, 0]);
            let mut all = vec![usual(&[&head[..], &data[..40]].concat())];
            for (i, part) in (1..).zip(data[40..].chunks(60)) {
                all.push(Pause(1));
                all.push(usual(&[&[0, 0x56, 0x83, i, 0], part].concat()));
            }
            all.push(Pause(1));
            all.push(usual(&[0, 0x51, 0x28, 0, 0, 255]));
            all
        };
        match *self {
            Gear::QckPrism => {
                let mut p = padded(&[0, 0x0e, 0, 2], 525);
                for (at, color) in [5, 0x11].into_iter().zip(colors) {
                    p[at..at + 3].copy_from_slice(color);
                    p[at + 3..at + 6].copy_from_slice(&[255, 0x32, 0xc8]);
                }
                for at in [0x0e, 0x19, 0x1a, 0x1c] {
                    p[at] = 1;
                }
                vec![Feature(p), usual(&[0, 0x0d])]
            }
            Gear::HyperxPad => {
                let mut all = vec![padded(&[0, 4, 0xf2, 0, 0, 0, 0, 0, 0, 2], 65)];
                all.extend(colors.chunks(16).map(|leds| {
                    let leds = leds.iter().flat_map(|[r, g, b]| [0x81, *r, *g, *b]);
                    padded(&[0].into_iter().chain(leds).collect::<Vec<_>>(), 65)
                }));
                all.into_iter().map(Feature).collect()
            }
            Gear::AsusPad | Gear::AsusStand => {
                let id = if *self == Gear::AsusPad { 0xee } else { 0 };
                (0..)
                    .zip(colors.chunks(15))
                    .map(|(i, leds)| {
                        let leds = leds.iter().flat_map(|[r, g, b]| [0, *r, *g, *b]);
                        let head = [id, 0xc0, 0x81, i, 0];
                        usual(&head.into_iter().chain(leds).collect::<Vec<_>>())
                    })
                    .collect()
            }
            Gear::CorsairPad { leds, .. } => vec![Write(after(&[0, 7, 0x22, leds, 0], 65))],
            Gear::BloodyPad | Gear::BloodyMouse => {
                vec![Feature(after(&[7, 3, 6, 2, 0, 0, 0, 0], 64))]
            }
            Gear::BloodyKeys => (0..3)
                .flat_map(|channel| {
                    let values: Vec<u8> = colors.iter().map(|c| c[channel]).collect();
                    let packet = |(i, part): (u8, &[u8])| {
                        let head = [7, 3, 6, 7 + channel as u8 * 2 + i, 0, 0];
                        Feature(padded(&[&head, part].concat(), 64))
                    };
                    (0..).zip(values.chunks(58)).map(packet).collect::<Vec<_>>()
                })
                .collect(),
            Gear::AorusM2 => vec![Feature(after(&[0xcd, 0], 8))],
            Gear::Roccat(_) => vec![Feature(after(&[0x0d, 0x0b], 11))],
            Gear::RoccatBurstAir => {
                let leds = (1..).zip(colors);
                let leds = leds.flat_map(|(i, [r, g, b])| [i, 255, *r, *g, *b]);
                let head = [6, 1, 0x4c, 6, 0x14];
                let all: Vec<u8> = head.into_iter().chain(leds).collect();
                vec![Feature(padded(&all, 30))]
            }
            Gear::RoccatAimo => {
                let leds = colors.iter().flat_map(|[r, g, b]| [*r, *g, *b, 0]);
                vec![Feature([0x0d, 0x2e].into_iter().chain(leds).collect())]
            }
            Gear::RoccatXp => {
                let leds = colors
                    .iter()
                    .flat_map(|[r, g, b]| [*r, *g, *b, 255, 255, 255]);
                vec![Feature([0x0d, 0x7a].into_iter().chain(leds).collect())]
            }
            Gear::RoccatProAir => {
                let head = [0, 0x10, 0x10, 0x0b, 0, 9, 100, 100, 100, 0x0b];
                vec![Write([&head[..], &first, &first].concat())]
            }
            Gear::RoccatHorde => {
                let mut p = after(&[0x18, 0x18, 255, 255], 22);
                let sum: u16 = p.iter().map(|&b| b as u16).sum();
                p.extend(sum.to_le_bytes());
                vec![Feature(p)]
            }
            Gear::RoccatPad => {
                let leds = colors.iter().flat_map(|[r, g, b]| [*r, *g, *b, 255]);
                vec![Feature([3].into_iter().chain(leds).collect())]
            }
            Gear::Mm(_) => vec![Write(after(&[0, 0x51, 0xa8, 0, 0], 65))],
            Gear::Mm712 => vec![Write(after(&[0, 0x5a, 0x81, 3], 65))],
            Gear::MasterKeys => (0..)
                .zip(colors.chunks(16))
                .map(|(i, leds)| usual(&[&[0, 0xc0, 2, i * 2, 0], &leds.concat()[..]].concat()))
                .collect(),
            Gear::CoolerMaster { .. } => parts(10),
            Gear::Ducky(_) => {
                let start = [0, 0x56, 0x81, 0, 0, 1, 0, 0, 0, 8, 0, 0, 0];
                let mut all = vec![usual(&[&start[..], &[0xaa; 4]].concat()), Pause(2)];
                all.extend(parts(8));
                all
            }
            Gear::Streak(_) => {
                let data = [&[15, 3], &flat()[..]].concat();
                let [low, high] = (data.len() as u16).to_le_bytes();
                (0..)
                    .zip(data.chunks(57))
                    .map(|(i, part)| {
                        let [at, more] = (i * 57u16).to_le_bytes();
                        usual(&[&[0, 15, low, high, 0, at, more, 0], part].concat())
                    })
                    .collect()
            }
            Gear::Streak65 => {
                let mut p = padded(&[15, 21, 0, 0, 0, 0, 0, 15, 3], 64);
                p[9..25].fill(255);
                p[25..28].copy_from_slice(&first);
                vec![Write(p)]
            }
            Gear::LightingNode { .. } => {
                let mut all = vec![];
                for (channel, leds) in (0..).zip(colors.chunks(150)) {
                    for (i, part) in (0..).zip(leds.chunks(50)) {
                        for color in 0..3u8 {
                            let mut p = vec![0, 0x32, channel, i * 50, part.len() as u8, color];
                            p.extend(part.iter().map(|c| c[color as usize]));
                            all.push(usual(&p));
                        }
                    }
                }
                all.push(usual(&[0, 0x33, 255]));
                all
            }
            Gear::Hue2 { leds, .. } => {
                let mut all = vec![];
                for (i, leds) in colors.chunks(leds.into()).enumerate() {
                    let channel = 1 << i;
                    for (group, part) in (0..).zip(leds.chunks(20)) {
                        let mut p = vec![0x22, 0x10 | group, channel, 0];
                        p.extend(part.iter().flat_map(|[r, g, b]| [*g, *r, *b]));
                        all.push(Write(padded(&p, 64)));
                    }
                    let apply = [
                        0x22, 0xa0, channel, 0, 1, 0, 0, 0x28, 0, 0, 0x80, 0, 0x32, 0, 0, 1,
                    ];
                    all.push(Write(padded(&apply, 64)));
                }
                all
            }
            Gear::UniHub { infinity } => {
                let size = if infinity { 65 } else { 353 };
                let mut all = vec![];
                for (i, leds) in (0..).zip(colors.chunks(96)) {
                    let begin = if infinity {
                        vec![0xe0, 0x10, 0x60, 1 + i / 2, 4]
                    } else {
                        // For six fans.
                        vec![0xe0, 0x10, 0x60, i << 4 | 6]
                    };
                    let leds: Vec<u8> = leds.iter().flat_map(dim).collect();
                    all.extend([
                        Write(padded(&begin, size)),
                        Pause(5),
                        Write(padded(&[&[0xe0, 0x30 + i], &leds[..]].concat(), 353)),
                        Pause(5),
                        Write(padded(&[0xe0, 0x10 + i, 1, 2], size)),
                        Pause(5),
                    ]);
                }
                all
            }
            Gear::Riing | Gear::RiingQuad => {
                let (leds, mode, size) = match self {
                    Gear::Riing => (20, 0x18, 65),
                    _ => (54, 0x24, 193),
                };
                (1..)
                    .zip(colors.chunks(leds))
                    .map(|(port, leds)| {
                        let leds = leds.iter().flat_map(|[r, g, b]| [*g, *r, *b]);
                        let head = [0, 0x32, 0x52, port, mode];
                        let all: Vec<u8> = head.into_iter().chain(leds).collect();
                        Write(padded(&all, size))
                    })
                    .collect()
            }
            Gear::RiingTrio => {
                let mut all = vec![];
                for (port, leds) in (1..).zip(colors.chunks(54)) {
                    for (i, part) in (1..).zip(leds.chunks(19)) {
                        let mut p = vec![0, 0x32, 0x52, port, 0x24, 3, i, 0];
                        p.extend(part.iter().flat_map(|[r, g, b]| [*g, *r, *b]));
                        all.push(usual(&p));
                    }
                }
                all
            }
            Gear::WraithPrism => {
                let leds: Vec<_> = PRISM.iter().zip(colors).collect();
                let packet = |part: &[(&u8, &Rgb)]| {
                    let mut p = vec![0, 0xc0, 1, part.len() as u8, 0];
                    p.extend(part.iter().flat_map(|(id, [r, g, b])| [**id, *r, *g, *b]));
                    usual(&p)
                };
                leds.chunks(15).map(packet).collect()
            }
            Gear::NzxtKraken => {
                let [r, g, b] = first;
                let ring = colors.iter().skip(1).copied().collect::<Vec<_>>().concat();
                vec![usual(&[&[2, 0x4c, 0, 0, 2, g, r, b], &ring[..]].concat())]
            }
            Gear::Hue1 => {
                let leds: Vec<u8> = colors.iter().flat_map(|[r, g, b]| [*g, *r, *b]).collect();
                let (one, two) = leds.split_at(57);
                vec![
                    usual(&[&[2, 0x4b, 0, 0, 0], one].concat()),
                    usual(&[&[3], two].concat()),
                ]
            }
            Gear::UniHubSl => (0..)
                .zip(colors.chunks(4))
                .flat_map(|(i, fans)| {
                    let leds: Vec<u8> = fans.iter().flat_map(|c| dim(c).repeat(16)).collect();
                    [
                        Write([&[0xe0, 0x30 + i], &leds[..]].concat()),
                        Pause(5),
                        Write(padded(&[0xe0, 0x10 + i, 1, 2], 11)),
                        Pause(5),
                    ]
                })
                .collect(),
            Gear::UniHubAl => {
                let mut all = vec![];
                for (i, channel) in (0..).zip(colors.chunks(80)) {
                    let (fans, edges) = channel.split_at(32);
                    for (part, leds) in [(i * 2, fans), (i * 2 + 1, edges)] {
                        let leds: Vec<u8> = leds.iter().flat_map(dim).collect();
                        all.extend([
                            Write(padded(&[0xe0, 0x10, 0x40, i + 1, 4], 65)),
                            Pause(5),
                            Write(padded(&[&[0xe0, 0x30 + part], &leds[..]].concat(), 146)),
                            Pause(5),
                            Write(padded(&[0xe0, 0x10 + part, 1, 2], 65)),
                            Pause(5),
                        ]);
                    }
                }
                all
            }
            Gear::Via => {
                let [hue, saturation, value] = hsv(first);
                vec![via(&[7, 3, 4, hue, saturation]), via(&[7, 3, 1, value])]
            }
            // See `play`.
            Gear::Evision | Gear::RedragonMouse => vec![],
        }
    }
    /// For those that keep every change: what makes them play a look by themselves. It wears their
    /// memory, so send it only when the look changes.
    pub fn play(&self, look: &Look) -> Option<Vec<Packet>> {
        let [r, g, b] = look.color;
        match self {
            Gear::Evision => {
                let mode = match look.effect {
                    Effect::Cycle => 4,
                    Effect::Breathing => 5,
                    Effect::Solid => 6,
                };
                let bright = match look.effect {
                    Effect::Cycle => look.brightness.min(100).div_ceil(25),
                    _ => 4,
                };
                let slowness = 5 - look.speed.min(100) / 20;
                let set = [6, 8, 0, 0, 0, mode, bright, slowness, 0, 0, r, g, b];
                let sum: u16 = set.iter().map(|&b| b as u16).sum();
                let [low, high] = sum.to_le_bytes();
                let steps = [
                    vec![4, 1, 0, 1],
                    [&[4, low, high], &set[..]].concat(),
                    vec![4, 2, 0, 2],
                ];
                let packets = steps.map(|p| [Write(padded(&p, 64)), Pause(20)]);
                Some(packets.into_iter().flatten().collect())
            }
            Gear::RedragonMouse => {
                let mode = match look.effect {
                    Effect::Solid => 2,
                    Effect::Breathing => 4,
                    Effect::Cycle => 8,
                };
                let set = [2, 0xf3, 0x49, 4, 6, 0, 0, 0, r, g, b, 1, 0, mode];
                Some(vec![
                    Feature(padded(&set, 16)),
                    Feature(padded(&[2, 0xf1, 2, 4], 16)),
                ])
            }
            _ => None,
        }
    }
}
/// Brighter than this isn't good for Lian Li's fans, which take red, blue, green.
fn dim(c: &Rgb) -> [u8; 3] {
    let sum: u16 = c.iter().map(|&v| v as u16).sum();
    let [r, g, b] = c.map(|v| (v as u32 * 460 / sum.max(460) as u32) as u8);
    [r, b, g]
}
fn via(bytes: &[u8]) -> Packet {
    Write(padded(&[&[0], bytes].concat(), 33))
}
/// VIA's version, then the brightness, effect and color of its lights.
pub fn via_questions() -> [Packet; 4] {
    [via(&[1]), via(&[8, 3, 1]), via(&[8, 3, 2]), via(&[8, 3, 4])]
}
/// What gives a keyboard its own lighting back, from its answers to those. None if it has no lights
/// that take colors this way.
pub fn via_own(answers: &[Vec<u8>]) -> Option<Vec<Packet>> {
    let [version, rest @ ..] = answers else {
        return None;
    };
    let new = u16::from_be_bytes([*version.get(1)?, *version.get(2)?]) >= 11;
    let set = |a: &Vec<u8>| Some(via(&[7, 3, *a.get(2)?, *a.get(3)?, *a.get(4)?]));
    (new && rest.iter().all(|a| a.first() == Some(&8)))
        .then(|| rest.iter().map(set).collect())
        .flatten()
}
/// Hue, saturation and value, each up to 255.
fn hsv([r, g, b]: Rgb) -> [u8; 3] {
    let max = r.max(g).max(b);
    let range = (max - r.min(g).min(b)) as i32;
    if range == 0 {
        return [0, 0, max];
    }
    let part = |a: u8, b: u8| (a as i32 - b as i32) * 256 / (6 * range);
    let hue = match max {
        _ if max == r => part(g, b),
        _ if max == g => 85 + part(b, r),
        _ => 170 + part(r, g),
    };
    [
        hue.rem_euclid(256) as u8,
        (255 * range / max as i32) as u8,
        max,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    const C: Rgb = [1, 2, 3];
    fn frames(g: Gear) -> Vec<Packet> {
        g.paint(&vec![C; g.leds().len()])
            .into_iter()
            .filter(|p| !matches!(p, Pause(_)))
            .collect()
    }
    fn bytes(p: &Packet) -> &[u8] {
        match p {
            Write(b) | Feature(b) => b,
            _ => &[],
        }
    }
    /// How many packets of which size, and how the first begins.
    fn check(g: Gear, count: usize, size: usize, start: &[u8]) -> Vec<Packet> {
        let all = frames(g);
        assert_eq!(all.len(), count, "{g:?}");
        assert!(all.iter().all(|p| bytes(p).len() == size), "{g:?}");
        assert_eq!(&bytes(&all[0])[..start.len()], start, "{g:?}");
        all
    }
    #[test]
    fn pads() {
        let p = frames(Gear::QckPrism);
        assert!(matches!((&p[0], &p[1]), (Feature(_), Write(_))));
        let first = [
            0, 0x0e, 0, 2, 0, 1, 2, 3, 255, 0x32, 0xc8, 0, 0, 0, 1, 0, 0, 1, 2, 3, 255, 0x32, 0xc8,
            0, 0, 1, 1, 0, 1,
        ];
        assert_eq!(bytes(&p[0]), padded(&first, 525));
        assert_eq!(bytes(&p[1]), padded(&[0, 0x0d], 65));
        let p = check(Gear::HyperxPad, 3, 65, &[0, 4, 0xf2, 0, 0, 0, 0, 0, 0, 2]);
        assert_eq!(bytes(&p[1])[..6], [0, 0x81, 1, 2, 3, 0x81]);
        let p = check(
            Gear::AsusPad,
            1,
            65,
            &[0xee, 0xc0, 0x81, 0, 0, 0, 1, 2, 3, 0],
        );
        assert_eq!(bytes(&p[0])[61..], [0, 1, 2, 3]);
        let p = check(Gear::AsusStand, 2, 65, &[0, 0xc0, 0x81, 0, 0, 0, 1, 2, 3]);
        assert_eq!(bytes(&p[1])[..9], [0, 0xc0, 0x81, 1, 0, 0, 1, 2, 3]);
        assert_eq!(bytes(&p[1])[16..18], [3, 0]);
        let pad = Gear::CorsairPad {
            leds: 15,
            control: 4,
        };
        assert_eq!(bytes(&pad.start()[1])[..6], [0, 7, 5, 2, 0, 4]);
        check(pad, 1, 65, &[0, 7, 0x22, 15, 0, 1, 2, 3, 1, 2, 3]);
        check(Gear::RoccatPad, 1, 9, &[3, 1, 2, 3, 255, 1, 2, 3, 255]);
    }
    #[test]
    fn mice() {
        let p = check(Gear::BloodyMouse, 1, 64, &[7, 3, 6, 2, 0, 0, 0, 0, 1, 2, 3]);
        assert_eq!(bytes(&p[0])[8 + 45..], [0; 11]);
        assert_eq!(
            bytes(&Gear::BloodyPad.stop()[0])[..9],
            [7, 3, 6, 0, 0, 0, 0, 0, 0]
        );
        check(Gear::AorusM2, 1, 8, &[0xcd, 0, 1, 2, 3, 0, 0, 0]);
        assert_eq!(
            Gear::Roccat(2).start(),
            [Feature(vec![0x0e, 6, 1, 1, 0, 255])]
        );
        assert_eq!(
            Gear::Roccat(2).stop(),
            [Feature(vec![0x0e, 6, 1, 0, 0, 255])]
        );
        check(Gear::Roccat(2), 1, 11, &[0x0d, 0x0b, 1, 2, 3, 1, 2, 3, 0]);
        let air = [6, 1, 0x4c, 6, 0x14, 1, 255, 1, 2, 3, 2, 255];
        check(Gear::RoccatBurstAir, 1, 30, &air);
        check(Gear::RoccatAimo, 1, 46, &[0x0d, 0x2e, 1, 2, 3, 0, 1]);
        check(
            Gear::RoccatXp,
            1,
            122,
            &[0x0d, 0x7a, 1, 2, 3, 255, 255, 255, 1],
        );
        let pro = [
            0, 0x10, 0x10, 0x0b, 0, 9, 100, 100, 100, 0x0b, 1, 2, 3, 1, 2, 3,
        ];
        check(Gear::RoccatProAir, 1, 16, &pro);
        check(
            Gear::Mm(2),
            1,
            65,
            &[0, 0x51, 0xa8, 0, 0, 1, 2, 3, 1, 2, 3, 0],
        );
        check(Gear::Mm712, 1, 65, &[0, 0x5a, 0x81, 3, 1, 2, 3, 0]);
    }
    #[test]
    fn keyboards() {
        let p = check(Gear::MasterKeys, 8, 65, &[0, 0xc0, 2, 0, 0, 1, 2, 3]);
        assert_eq!(bytes(&p[7])[..5], [0, 0xc0, 2, 14, 0]);
        let k = Gear::CoolerMaster {
            effect: 9,
            profile: 5,
            wake: false,
            custom: false,
        };
        let start = k.start();
        assert_eq!(bytes(&start[0])[..3], [0, 0x41, 5]);
        assert_eq!(bytes(&start[1])[..6], [0, 0x51, 0, 0, 0, 5]);
        let effect = [
            0, 0x56, 0x81, 0, 0, 1, 0, 0, 0, 9, 0, 0, 0, 0xbb, 0xbb, 0xbb, 0xbb,
        ];
        assert_eq!(bytes(&start[2]), padded(&effect, 65));
        let head = [
            0, 0x56, 0x83, 0, 0, 1, 0, 0, 0, 0x80, 1, 0, 0xc1, 0, 0, 0, 0, 255, 255, 255, 255,
        ];
        let p = check(k, 11, 65, &head);
        assert_eq!(bytes(&p[0])[21..29], [0, 0, 0, 0, 1, 2, 3, 1]);
        // 40 bytes were in the first, so the next begins with a green.
        assert_eq!(bytes(&p[1])[..8], [0, 0x56, 0x83, 1, 0, 2, 3, 1]);
        assert_eq!(bytes(&p[10])[..7], [0, 0x51, 0x28, 0, 0, 255, 0]);
        assert_eq!(bytes(&k.stop()[0])[..3], [0, 0x41, 0]);
        let p = check(
            Gear::Ducky(132),
            10,
            65,
            &[0, 0x56, 0x81, 0, 0, 1, 0, 0, 0, 8, 0, 0, 0, 0xaa],
        );
        assert_eq!(bytes(&p[1])[..13], head[..13]);
        assert_eq!(bytes(&p[1])[25..28], C);
        // 2 + 124 * 3 bytes, 57 in each packet.
        let p = check(
            Gear::Streak(124),
            7,
            65,
            &[0, 15, 0x76, 1, 0, 0, 0, 0, 15, 3, 1, 2, 3],
        );
        assert_eq!(bytes(&p[1])[..9], [0, 15, 0x76, 1, 0, 57, 0, 0, 2]);
        let p = check(Gear::Streak65, 1, 64, &[15, 21, 0, 0, 0, 0, 0, 15, 3, 255]);
        assert_eq!(bytes(&p[0])[24..29], [255, 1, 2, 3, 0]);
        check(Gear::RoccatHorde, 1, 24, &[0x18, 0x18, 255, 255, 1, 2, 3]);
        let sum = 2 * 0x18 + 2 * 255 + 6 * 6u16;
        assert_eq!(
            bytes(&frames(Gear::RoccatHorde)[0])[22..],
            sum.to_le_bytes()
        );
        // Each key's red in the first two packets, green in the next.
        let p = check(Gear::BloodyKeys, 6, 64, &[7, 3, 6, 7, 0, 0, 1, 1]);
        assert_eq!(bytes(&p[1])[3..7], [8, 0, 0, 1]);
        assert_eq!(bytes(&p[1])[6 + 46..], [0; 12]);
        assert_eq!(bytes(&p[5])[3..7], [12, 0, 0, 3]);
    }
    #[test]
    fn cooling() {
        let node = Gear::LightingNode { channels: 2 };
        assert_eq!(bytes(&node.start()[1])[..4], [0, 0x38, 1, 2]);
        assert_eq!(bytes(&node.stop()[1])[..4], [0, 0x38, 1, 1]);
        // 3 parts of 50 LEDs, 3 colors, 2 channels, and one to show them.
        let p = check(node, 19, 65, &[0, 0x32, 0, 0, 50, 0, 1, 1]);
        assert_eq!(bytes(&p[1])[..7], [0, 0x32, 0, 0, 50, 1, 2]);
        assert_eq!(bytes(&p[17])[..7], [0, 0x32, 1, 100, 50, 2, 3]);
        assert_eq!(bytes(&p[18])[..3], [0, 0x33, 255]);
        let p = check(
            Gear::Hue2 {
                channels: 2,
                leds: 40,
            },
            6,
            64,
            &[0x22, 0x10, 1, 0, 2, 1, 3],
        );
        assert_eq!(bytes(&p[1])[..7], [0x22, 0x11, 1, 0, 2, 1, 3]);
        let apply = [
            0x22, 0xa0, 2, 0, 1, 0, 0, 0x28, 0, 0, 0x80, 0, 0x32, 0, 0, 1,
        ];
        assert_eq!(bytes(&p[5]), padded(&apply, 64));
        assert_eq!(
            frames(Gear::Hue2 {
                channels: 3,
                leds: 20
            })
            .len(),
            6
        );
        let p = frames(Gear::UniHub { infinity: true });
        assert_eq!(p.len(), 24);
        assert_eq!(bytes(&p[21]), padded(&[0xe0, 0x10, 0x60, 4, 4], 65));
        assert_eq!(bytes(&p[22])[..6], [0xe0, 0x37, 1, 3, 2, 1]);
        assert_eq!(bytes(&p[22]).len(), 353);
        assert_eq!(bytes(&p[23]), padded(&[0xe0, 0x17, 1, 2], 65));
        let p = frames(Gear::UniHub { infinity: false });
        assert_eq!(p.len(), 12);
        assert_eq!(bytes(&p[9]), padded(&[0xe0, 0x10, 0x60, 0x36], 353));
        // Too bright for these fans, so it's dimmed.
        let white = Gear::UniHub { infinity: false }.paint(&[[255; 3]; 384]);
        let color = white
            .iter()
            .find(|p| bytes(p).get(1) == Some(&0x30))
            .unwrap();
        assert_eq!(bytes(color)[2..5], [153; 3]);
        assert_eq!(bytes(&Gear::Riing.start()[0])[..3], [0, 0xfe, 0x33]);
        let p = check(Gear::Riing, 5, 65, &[0, 0x32, 0x52, 1, 0x18, 2, 1, 3]);
        assert_eq!(bytes(&p[4])[..4], [0, 0x32, 0x52, 5]);
        check(Gear::RiingQuad, 5, 193, &[0, 0x32, 0x52, 1, 0x24, 2, 1, 3]);
        let p = check(
            Gear::RiingTrio,
            15,
            65,
            &[0, 0x32, 0x52, 1, 0x24, 3, 1, 0, 2, 1, 3],
        );
        assert_eq!(bytes(&p[2])[..9], [0, 0x32, 0x52, 1, 0x24, 3, 3, 0, 2]);
        let p = check(
            Gear::WraithPrism,
            2,
            65,
            &[0, 0xc0, 1, 15, 0, 0, 1, 2, 3, 1],
        );
        assert_eq!(bytes(&p[1])[..9], [0, 0xc0, 1, 2, 0, 10, 1, 2, 3]);
    }
    #[test]
    fn older_hubs() {
        let p = check(
            Gear::NzxtKraken,
            1,
            65,
            &[2, 0x4c, 0, 0, 2, 2, 1, 3, 1, 2, 3, 1],
        );
        assert_eq!(bytes(&p[0])[29..34], [1, 2, 3, 0, 0]);
        assert_eq!(bytes(&Gear::Hue1.start()[0])[..3], [1, 0x5c, 0]);
        assert_eq!(bytes(&Gear::Hue1.start()[1])[..3], [1, 0x5d, 0]);
        // 40 LEDs: 57 bytes in the first packet, 63 in the next.
        let p = check(Gear::Hue1, 2, 65, &[2, 0x4b, 0, 0, 0, 2, 1, 3]);
        assert_eq!(bytes(&p[0])[59..], [2, 1, 3, 0, 0, 0]);
        assert_eq!(bytes(&p[1])[..4], [3, 2, 1, 3]);
        assert_eq!(bytes(&p[1])[61..], [2, 1, 3, 0]);

        let start = Gear::UniHubSl.start();
        let start: Vec<_> = start.iter().filter(|p| !bytes(p).is_empty()).collect();
        assert_eq!(bytes(start[3]), padded(&[0xe0, 0x10, 0x32, 0x34], 11));
        assert_eq!(bytes(start[4]), padded(&[0xe0, 0x10, 0x34], 11));
        // One color for each fan of 16 LEDs.
        let mut fans = vec![[0; 3]; 16];
        fans[13] = C;
        let p = Gear::UniHubSl.paint(&fans);
        let p: Vec<_> = p.iter().filter(|p| !bytes(p).is_empty()).collect();
        assert_eq!(p.len(), 8);
        assert_eq!(bytes(p[6]).len(), 194);
        assert_eq!(bytes(p[6])[..2], [0xe0, 0x33]);
        assert_eq!(bytes(p[6])[47..53], [0, 0, 0, 1, 3, 2]);
        assert_eq!(bytes(p[6])[95..101], [1, 3, 2, 0, 0, 0]);
        assert_eq!(bytes(p[7]), padded(&[0xe0, 0x13, 1, 2], 11));

        // The fans, then their edges.
        let p = frames(Gear::UniHubAl);
        assert_eq!(p.len(), 24);
        assert_eq!(bytes(&p[21]), padded(&[0xe0, 0x10, 0x40, 4, 4], 65));
        assert_eq!(bytes(&p[22]).len(), 146);
        assert_eq!(bytes(&p[22])[..5], [0xe0, 0x37, 1, 3, 2]);
        assert_eq!(bytes(&p[19])[95..100], [1, 3, 2, 0, 0]);
        assert_eq!(bytes(&p[23]), padded(&[0xe0, 0x17, 1, 2], 65));
        assert_eq!(Gear::UniHubSl.firmware(), Some("v1.8"));
        assert_eq!(Gear::UniHubAl.firmware(), Some("v1.7"));
        assert_eq!(Gear::UniHub { infinity: true }.firmware(), None);
    }
    #[test]
    fn cooler_master_without_an_effect() {
        let k = |effect, profile, custom| Gear::CoolerMaster {
            effect,
            profile,
            wake: false,
            custom,
        };
        let start = k(0, 12, false).start();
        assert_eq!(start.len(), 2);
        assert_eq!(bytes(&start[1])[..6], [0, 0x51, 0, 0, 0, 12]);
        let start = k(1, 0, true).start();
        assert_eq!(bytes(&start[1])[..3], [0, 0x41, 0x80]);
        assert_eq!(
            bytes(&start[2])[..11],
            [0, 0x56, 0x81, 0, 0, 1, 0, 0, 0, 1, 0]
        );
    }
    #[test]
    fn keychron() {
        let start = Gear::Via.start();
        assert_eq!(bytes(&start[0]), padded(&[0, 7, 3, 2, 1], 33));
        let show = |c| {
            let p = Gear::Via.paint(&[c]);
            assert!(p.iter().all(|p| bytes(p).len() == 33 && bytes(p)[1] != 9));
            [bytes(&p[0])[1..6].to_vec(), bytes(&p[1])[1..5].to_vec()]
        };
        assert_eq!(
            show([255, 0, 0]),
            [vec![7, 3, 4, 0, 255], vec![7, 3, 1, 255]]
        );
        assert_eq!(
            show([0, 128, 0]),
            [vec![7, 3, 4, 85, 255], vec![7, 3, 1, 128]]
        );
        assert_eq!(show([0, 0, 255])[0], [7, 3, 4, 170, 255]);
        assert_eq!(
            show([200, 200, 200]),
            [vec![7, 3, 4, 0, 0], vec![7, 3, 1, 200]]
        );
        assert_eq!(show([0; 3])[1], [7, 3, 1, 0]);
        // What it played before is given back.
        let answers = |version, first: u8| {
            [
                vec![1, 0, version],
                vec![first, 3, 1, 90],
                vec![8, 3, 2, 14],
                vec![8, 3, 4, 20, 30],
            ]
            .map(|a| padded(&a, 32))
        };
        let back = via_own(&answers(12, 8)).unwrap();
        let back: Vec<_> = back.iter().map(|p| bytes(p)[1..6].to_vec()).collect();
        assert_eq!(
            back,
            [[7, 3, 1, 90, 0], [7, 3, 2, 14, 0], [7, 3, 4, 20, 30]]
        );
        // Too old, without such lights, or silent.
        assert_eq!(via_own(&answers(9, 8)), None);
        assert_eq!(via_own(&answers(12, 255)), None);
        assert_eq!(via_own(&[vec![], vec![], vec![], vec![]]), None);
    }
    #[test]
    fn those_that_keep_changes_play_by_themselves() {
        let look = |effect, color, speed| Look {
            effect,
            color,
            brightness: 60,
            speed,
        };
        let play = |g: Gear, l| -> Vec<Vec<u8>> {
            let all = g.play(&l).unwrap();
            all.iter()
                .map(|p| bytes(p).to_vec())
                .filter(|p| !p.is_empty())
                .collect()
        };
        let p = play(Gear::Evision, look(Effect::Solid, C, 0));
        assert_eq!(p[0], padded(&[4, 1, 0, 1], 64));
        assert_eq!(
            p[1],
            padded(&[4, 0x23, 0, 6, 8, 0, 0, 0, 6, 4, 5, 0, 0, 1, 2, 3], 64)
        );
        assert_eq!(p[2], padded(&[4, 2, 0, 2], 64));
        let p = play(Gear::Evision, look(Effect::Breathing, C, 100));
        assert_eq!(p[1][8..16], [5, 4, 0, 0, 0, 1, 2, 3]);
        let p = play(Gear::Evision, look(Effect::Cycle, [0; 3], 40));
        assert_eq!(p[1][8..13], [4, 3, 3, 0, 0]);

        let p = play(Gear::RedragonMouse, look(Effect::Solid, C, 0));
        assert_eq!(
            p[0],
            padded(&[2, 0xf3, 0x49, 4, 6, 0, 0, 0, 1, 2, 3, 1, 0, 2], 16)
        );
        assert_eq!(p[1], padded(&[2, 0xf1, 2, 4], 16));
        let p = play(Gear::RedragonMouse, look(Effect::Cycle, [0; 3], 0));
        assert_eq!(p[0][13], 8);
        // The others get live colors.
        assert!(Gear::Hue1.play(&look(Effect::Solid, C, 0)).is_none());
    }
}
