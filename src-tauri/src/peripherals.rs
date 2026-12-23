//! The packets that light and question the devices of other brands. Nothing here
//! saves to a device: what it shows by itself comes back when the app closes or it's replugged.
use crate::gear::Gear;
use crate::{audio::Audio, headset_frames::*};
use serde::Deserialize;

pub type Rgb = [u8; 3];

/// Something to send to a device. The first byte is the report number.
#[derive(Clone, Debug, PartialEq)]
pub enum Packet {
    Write(Vec<u8>),
    Feature(Vec<u8>),
    /// Milliseconds the device needs before the next one.
    Pause(u64),
    /// Like Write, but the device doesn't answer it.
    Tell(Vec<u8>),
    /// Written, then the answer is fetched as the input report with this number.
    Poll(Vec<u8>, u8),
    /// Fetches an input report that only gets the device ready.
    Wake(u8),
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
    /// Corsair keyboards from before 2020. `more` LEDs: macro keys and a light bar.
    CorsairKeys {
        more: bool,
        keys: Mapping,
    },
    /// The K55, in three parts.
    CorsairZones {
        keys: Mapping,
    },
    CorsairMouse,
    /// One color for the whole keyboard; see devices/royuan.rs.
    Royuan,
    AsusKeys(AsusKeys),
    AsusBar,
    /// The logo, then the wheel, then the glow under the mouse.
    AsusMouse {
        zones: u8,
        /// Full brightness.
        bright: u8,
        interface: u8,
    },
    AsusMouseLeds(u8),
    AsusSpatha,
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
    #[serde(rename = "rival650")]
    Rival650,
    #[serde(rename = "rival700")]
    Rival700,
    Sensei,
    #[serde(rename = "apex_m750")]
    ApexM750,
    /// The Apex and Apex 350, in five parts.
    ApexOld,
    #[serde(rename = "arctis5")]
    Arctis5,
    Siberia,
    /// HyperX.
    Origins,
    #[serde(rename = "elite2")]
    Elite2,
    #[serde(rename = "origins60")]
    Origins60,
    #[serde(rename = "origins2")]
    Origins2,
    AlloyFps,
    AlloyElite,
    Eve,
    Haste,
    FpsPro,
    Raid,
    Surge,
    Dart,
    /// Razer headsets. The older ones have one light.
    Kraken {
        /// Where the mode is kept: 0x1008 or 0x172d.
        mode: u16,
    },
    #[serde(rename = "kraken_v3")]
    KrakenV3(u8),
    #[serde(rename = "kraken_v4")]
    KrakenV4 {
        leds: u8,
        wireless: bool,
    },
    /// The device says what it has; see devices/logitech.rs.
    Logitech,
    /// More brands, mousepads, fans and coolers. Last, because these are looked for if nothing
    /// above fits.
    #[serde(untagged)]
    Gear(Gear),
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
/// Whether an older Corsair keyboard stops typing under an app's control until it's told what each
/// key does. The keys that aren't there have to be left out.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mapping {
    None,
    Ansi,
    /// European, once the keyboard said so.
    Iso,
    /// The K70 MK.2 and its relatives.
    #[serde(rename = "k70")]
    K70,
    #[serde(rename = "k70_iso")]
    K70Iso,
}
/// Which keys have a light.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AsusKeys {
    Tuf,
    #[serde(rename = "tuf_k3_gen2")]
    TufK3Gen2,
    Azoth,
    Falchion,
    Scope,
    ScopeTkl,
    #[serde(rename = "scope2")]
    Scope2,
    #[serde(rename = "scope2_96")]
    Scope296,
    #[serde(rename = "scope2_96_rx")]
    Scope296Rx,
    Flare,
    #[serde(rename = "flare2")]
    Flare2,
    #[serde(rename = "flare2_animate")]
    Flare2Animate,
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
    NovaElite,
    GameBuds,
    Void,
    Virtuoso,
    /// The Cloud III Wireless and Cloud II Core Wireless.
    #[serde(rename = "cloud3")]
    Cloud3,
    /// HyperX's Cloud II Wireless and Flight S from when it was Kingston's.
    Kingston,
    #[serde(rename = "cloud_alpha2")]
    CloudAlpha2,
    #[serde(rename = "shark_v2")]
    SharkV2,
    /// It's never asked, only listened to; see Listener in devices/battery.rs.
    #[serde(rename = "shark_v3")]
    SharkV3,
    #[serde(rename = "shark_v3_pro")]
    SharkV3Pro,
    /// Asked by devices/kraken.rs.
    #[serde(rename = "kraken_v3_pro")]
    KrakenV3Pro,
    #[serde(rename = "astro_a50")]
    AstroA50,
    Inzone,
    Maxwell,
    /// Logitech's newer headsets.
    Centurion,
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
/// The key at each LED of an older Corsair keyboard, by its HID usage. Macro keys count as Escape and
/// media keys as the ones below them; 0 is anything else.
const CORSAIR_KEYS: [u8; 144] = [
    0x29, 0x35, 0x2b, 0x39, 0xe1, 0xe0, 0x45, 0x2e, 0, 0x5f, 0x29, 0, 0x3a, 0x1e, 0x14, 4, 0x64,
    0xe3, 0x46, 0, 0x56, 0x60, 0x29, 0, 0x3b, 0x1f, 0x1a, 0x16, 0x1d, 0xe2, 0x47, 0x2a, 0x53, 0x61,
    0x29, 0, 0x3c, 0x20, 8, 7, 0x1b, 0, 0x48, 0x4c, 0x54, 0, 0x29, 0, 0x3d, 0x21, 0x15, 9, 6, 0x2c,
    0x49, 0x4d, 0x55, 0x5c, 0x29, 0, 0x3e, 0x22, 0x17, 0xa, 0x19, 0, 0x4a, 0x4e, 0x56, 0x5d, 0x29,
    0, 0x3f, 0x23, 0x1c, 0xb, 5, 0, 0x4b, 0xe5, 0x53, 0x5e, 0x29, 0, 0x40, 0x24, 0x18, 0xd, 0x11,
    0xe6, 0x30, 0xe4, 0x54, 0x59, 0x29, 0, 0x41, 0x25, 0xc, 0xe, 0x10, 0xe7, 0x31, 0x52, 0x55,
    0x5a, 0x29, 0, 0x42, 0x26, 0x12, 0xf, 0x36, 0x65, 0, 0x50, 0x56, 0x5b, 0x29, 0, 0x43, 0x27,
    0x13, 0x33, 0x37, 0, 0x28, 0x51, 0x57, 0x62, 0x29, 0, 0x44, 0x2d, 0x2f, 0x34, 0x38, 0, 0, 0x4f,
    0x58, 0x63, 0x29, 0,
];
/// The light bar of a K95 Platinum, from left to right.
const CORSAIR_BAR: [usize; 19] = [
    144, 145, 146, 158, 160, 147, 148, 149, 150, 151, 152, 153, 154, 155, 159, 162, 161, 156, 157,
];
/// Where the HyperX Alloy FPS and Elite take each key's light, and which key it is.
const ALLOY_KEYS: [(usize, u8); 106] = [
    (0x8, 0x29),
    (0x9, 0x35),
    (0xa, 0x2b),
    (0xb, 0x39),
    (0xc, 0xe1),
    (0xd, 0xe0),
    (0xe, 0x45),
    (0xf, 0x2e),
    (0x10, 0x42),
    (0x11, 0x26),
    (0x12, 0x12),
    (0x13, 0xf),
    (0x14, 0x36),
    (0x15, 0x65),
    (0x16, 0x32),
    (0x17, 0x50),
    (0x18, 0x3a),
    (0x19, 0x1e),
    (0x1a, 0x14),
    (0x1b, 0x4),
    (0x1c, 0x64),
    (0x1d, 0xe3),
    (0x1e, 0x46),
    (0x20, 0x43),
    (0x21, 0x27),
    (0x22, 0x13),
    (0x23, 0x33),
    (0x24, 0x37),
    (0x26, 0x28),
    (0x27, 0x51),
    (0x28, 0x3b),
    (0x29, 0x1f),
    (0x2a, 0x1a),
    (0x2b, 0x16),
    (0x2c, 0x1d),
    (0x2d, 0xe2),
    (0x2e, 0x47),
    (0x2f, 0x2a),
    (0x30, 0x44),
    (0x31, 0x2d),
    (0x32, 0x2f),
    (0x33, 0x34),
    (0x34, 0x38),
    (0x37, 0x4f),
    (0x38, 0x3c),
    (0x39, 0x20),
    (0x3a, 0x8),
    (0x3b, 0x7),
    (0x3c, 0x1b),
    (0x3e, 0x48),
    (0x3f, 0x4c),
    (0x41, 0x5f),
    (0x44, 0x53),
    (0x45, 0x5e),
    (0x48, 0x3d),
    (0x49, 0x21),
    (0x4a, 0x15),
    (0x4b, 0x9),
    (0x4c, 0x6),
    (0x4d, 0x2c),
    (0x4e, 0x49),
    (0x4f, 0x4d),
    (0x51, 0x60),
    (0x54, 0x54),
    (0x55, 0x59),
    (0x58, 0x3e),
    (0x59, 0x22),
    (0x5a, 0x17),
    (0x5b, 0xa),
    (0x5c, 0x19),
    (0x5e, 0x4a),
    (0x5f, 0x4e),
    (0x61, 0x61),
    (0x64, 0x55),
    (0x65, 0x5a),
    (0x68, 0x3f),
    (0x69, 0x23),
    (0x6a, 0x1c),
    (0x6b, 0xb),
    (0x6c, 0x5),
    (0x6e, 0x4b),
    (0x6f, 0xe5),
    (0x74, 0x56),
    (0x75, 0x5b),
    (0x78, 0x40),
    (0x79, 0x24),
    (0x7a, 0x18),
    (0x7b, 0xd),
    (0x7c, 0x11),
    (0x7d, 0xe6),
    (0x7e, 0x30),
    (0x7f, 0xe4),
    (0x81, 0x5c),
    (0x84, 0x57),
    (0x85, 0x62),
    (0x88, 0x41),
    (0x89, 0x25),
    (0x8a, 0xc),
    (0x8b, 0xe),
    (0x8c, 0x10),
    (0x8d, 0xe7),
    (0x8e, 0x31),
    (0x8f, 0x52),
    (0x91, 0x5d),
    (0x94, 0x58),
    (0x95, 0x63),
];
/// Where the Alloy Elite takes its light bar's and then its media keys' red, green and blue.
const ELITE_EXTRA: [[usize; 3]; 22] = [
    [0x8, 0x29, 0x39],
    [0x48, 0x28, 0x38],
    [0x88, 0x78, 0x68],
    [0x9, 0x19, 0x3a],
    [0x89, 0x79, 0x69],
    [0xa, 0x1a, 0x2a],
    [0x8a, 0x7a, 0x6a],
    [0xb, 0x1b, 0x2b],
    [0x8b, 0x7b, 0x6b],
    [0xc, 0x1c, 0x2c],
    [0x8c, 0x7c, 0x6c],
    [0xd, 0x1d, 0x2d],
    [0x8d, 0x7d, 0x6d],
    [0xe, 0x1e, 0x2e],
    [0x8f, 0x6e, 0x5e],
    [0x8e, 0x7e, 0x5d],
    [0xf, 0x1f, 0x2f],
    [0x4f, 0x6f, 0x5f],
    [0x92, 0x82, 0x72],
    [0x13, 0x23, 0x33],
    [0x93, 0x83, 0x73],
    [0x12, 0x22, 0x32],
];
/// The logo, the wheel, then three on each side.
const RIVAL_650: [(u8, f64); 8] = [
    (0x11, 0.5),
    (0x10, 0.5),
    (0x12, 0.0),
    (0x14, 0.0),
    (0x16, 0.0),
    (0x13, 1.0),
    (0x15, 1.0),
    (0x17, 1.0),
];
impl AsusKeys {
    /// The LEDs' numbers and how far right they are. They count down the columns, eight to each.
    fn leds(self) -> Vec<(u8, f64)> {
        // The rows that have a light in each column.
        let columns: &[u8] = match self {
            AsusKeys::Tuf => &[
                0x3f, 0x30, 0x3e, 0x1f, 0x1f, 0x1f, 0x3f, 0x1e, 0x1f, 0x3f, 0x1f, 0x3f, 0x2f, 0xf,
                1, 0x3f, 0x27, 0x37, 0x27, 0x3e, 0x1e, 0x3e, 0x16,
            ],
            AsusKeys::TufK3Gen2 => &[
                0x3f, 0x2e, 0x3f, 0x1f, 0x1f, 0x1f, 0x3f, 0x1f, 0x1f, 0x1f, 0x3e, 0x3f, 7, 0x31,
                0x3f, 0x3f, 0x3f, 0x3f, 0x17,
            ],
            AsusKeys::Azoth => &[
                0x3f, 0x3f, 0x3f, 0x1f, 0x1f, 0x1f, 0x3f, 0x1f, 0x1f, 0x1f, 0x3f, 0x3f, 0x37, 0x2e,
                0x30, 0x3e,
            ],
            AsusKeys::Falchion => &[
                0x1f, 0x1f, 0x1f, 0xf, 0xf, 0xf, 0x1f, 0xf, 0xf, 0x1f, 0x1f, 0x1f, 0x1f, 0x1f, 0x1f,
            ],
            AsusKeys::Scope => &[
                0x3f, 0x10, 0x3e, 0x3f, 0x1f, 0x1f, 0x3f, 0x1e, 0x1f, 0x3f, 0x1f, 0x3f, 0x2f, 0xf,
                1, 0x3f, 0x27, 0x37, 0x27, 0x3e, 0x1e, 0x3f, 0x17,
            ],
            AsusKeys::ScopeTkl => &[
                0x7f, 0x50, 0x5e, 0x5f, 0x5f, 0x5f, 0x7f, 0x5e, 0x5f, 0x73, 0x5f, 0x7f, 0x6f, 0x4f,
                0x41, 0x7f, 0x67, 0x76, 0x67, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40,
            ],
            AsusKeys::Scope2 => &[
                0x3f, 0x30, 0x3e, 0x1f, 0x1f, 0x3f, 0x3f, 0x3e, 0x1f, 0x3f, 0x1f, 0x3f, 0x2f, 0xf,
                1, 0x3f, 0x27, 0x37, 0x27, 0x3e, 0x1f, 0x3e, 0x16,
            ],
            AsusKeys::Scope296 => &[
                0x3f, 0x3f, 0x3f, 0x1f, 0x1f, 0x3f, 0x3f, 0x3f, 0x1f, 0x1f, 0x3f, 0x3f, 0x3f, 0x2f,
                0x31, 0x3f, 0x3f, 0x3f, 0x16,
            ],
            AsusKeys::Scope296Rx => &[
                0x3f, 0x3f, 0x3f, 0x1f, 0x3f, 0x3f, 0x3f, 0x3f, 0x3f, 0x1f, 0x3f, 0x3f, 0x3f, 0x2b,
                0x31, 0x3f, 0x3f, 0x3f, 0x16,
            ],
            AsusKeys::Flare => &[
                0x3f, 0x30, 0x3e, 0x1f, 0x1f, 0x1f, 0x3f, 0x1e, 0x1f, 0x3f, 0x1f, 0x3f, 0x2f, 0xf,
                1, 0x3f, 0x27, 0x37, 0x27, 0x3e, 0x1e, 0x3e, 0x16, 7,
            ],
            AsusKeys::Flare2 => &[
                0x3f, 0x10, 0x3e, 0x3f, 0x1f, 0x1f, 0x3f, 0x1e, 0x1f, 0x3f, 0x1f, 0x3f, 0x2f, 0xf,
                1, 0x3f, 0x27, 0x37, 0x27, 0x3e, 0x1e, 0x3f, 0x17,
            ],
            AsusKeys::Flare2Animate => &[
                0x7f, 0x50, 0x7e, 0x7f, 0x5f, 0x5f, 0x7f, 0x5e, 0x5f, 0x7f, 0x5f, 0x7f, 0x6f, 0x4f,
                0x41, 0x7f, 0x67, 0x77, 0x67, 0x7e, 0x5e, 0x7e, 0x56, 0x40, 0x40, 0x40, 0x40, 0x40,
                0x40, 0x40,
            ],
        };
        let xs = spread(columns.len());
        let leds = (0..).zip(columns).zip(xs).flat_map(|((c, rows), x)| {
            (0..8)
                .filter(move |r| rows >> r & 1 == 1)
                .map(move |r| (c * 8 + r, x))
        });
        leds.collect()
    }
}
/// Bytes padded with zeros to the length the device takes.
/// A report for a Royuan board. The one that sets the light has its checksum a byte later.
pub fn royuan(command: &[u8]) -> Vec<u8> {
    let mut p = padded(&[&[0], command].concat(), 65);
    let at = if command[0] == 7 { 9 } else { 8 };
    p[at] = 0xFF - p[..at].iter().fold(0, |a: u8, b| a.wrapping_add(*b));
    p
}
pub fn padded(bytes: &[u8], length: usize) -> Vec<u8> {
    let mut p = bytes.to_vec();
    p.resize(length, 0);
    p
}
pub fn razer(id: u8, size: u8, class: u8, command: u8, args: &[u8]) -> Packet {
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
            // Royuan boards are opened by devices/royuan.rs.
            Lamp::Razer { .. } | Lamp::Logitech | Lamp::Royuan => return None,
            Lamp::Gear(gear) => gear.place(),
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
            Lamp::CorsairKeys { .. } | Lamp::CorsairZones { .. } | Lamp::CorsairMouse => {
                &[(1, 0xffc2)]
            }
            Lamp::AsusKeys(_) => &[(1, 0xff00)],
            Lamp::AsusBar => &[(2, 0xff00)],
            Lamp::AsusMouse { interface: 1, .. } => &[(1, 0xff01)],
            Lamp::AsusMouse { interface: 2, .. } => &[(2, 0xff01)],
            Lamp::AsusMouse { .. } | Lamp::AsusMouseLeds(_) => &[(0, 0xff01)],
            Lamp::AsusSpatha => &[(1, 8)],
            Lamp::Kraken { .. } | Lamp::KrakenV3(_) => &[(3, 12)],
            Lamp::KrakenV4 { .. } => &[(5, 0xff14)],
            Lamp::Rival650 | Lamp::ApexOld => &[(0, ANY)],
            Lamp::ApexM750 | Lamp::Eve => &[(2, ANY)],
            Lamp::Arctis5 => &[(5, ANY)],
            Lamp::Siberia | Lamp::Origins2 => &[(3, ANY)],
            Lamp::AlloyFps | Lamp::AlloyElite => &[(2, 0xff01)],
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
            Lamp::CorsairKeys { more, .. } => (0..if more { 168 } else { 144 })
                .map(|i| match CORSAIR_KEYS.get(i) {
                    Some(&key) => key_x(key),
                    None => {
                        let at = CORSAIR_BAR.iter().position(|&led| led == i);
                        at.unwrap_or(0) as f64 / 18.0
                    }
                })
                .collect(),
            Lamp::CorsairZones { .. } | Lamp::AsusSpatha => spread(3),
            Lamp::CorsairMouse => vec![0.5; 15],
            Lamp::AsusKeys(keys) => keys.leds().into_iter().map(|(_, x)| x).collect(),
            Lamp::AsusBar => spread(5),
            Lamp::AsusMouse { zones, .. } => vec![0.5; zones.into()],
            Lamp::AsusMouseLeds(n) | Lamp::KrakenV3(n) => spread(n.into()),
            Lamp::KrakenV4 { leds, .. } => spread(leds.into()),
            Lamp::Kraken { .. } | Lamp::Siberia => vec![0.5],
            Lamp::Rival650 => RIVAL_650.map(|(_, x)| x).to_vec(),
            Lamp::ApexM750 => spread(22).repeat(6),
            // Letters, number pad, top row, macro keys, logo.
            Lamp::ApexOld => vec![0.3, 0.9, 0.3, 0.0, 0.5],
            Lamp::Arctis5 => spread(2),
            Lamp::Origins2 => (0..74).map(|i| (i % 15) as f64 / 14.0).collect(),
            Lamp::AlloyFps => ALLOY_KEYS.map(|(_, key)| key_x(key)).to_vec(),
            Lamp::AlloyElite => ALLOY_KEYS
                .iter()
                .map(|(_, key)| key_x(*key))
                .chain(spread(18))
                .chain([0x53, 0x54, 0x55, 0x56].map(key_x))
                .collect(),
            Lamp::Eve => spread(10),
            Lamp::Logitech => vec![],
            Lamp::Royuan => vec![0.5],
            Lamp::Gear(gear) => gear.leds(),
        }
    }
    /// Milliseconds until unchanged colors have to be sent again.
    pub fn keep(&self) -> u64 {
        match self {
            Lamp::Origins | Lamp::Elite2 | Lamp::Origins60 | Lamp::Haste => 500,
            Lamp::FpsPro | Lamp::Raid | Lamp::Surge => 500,
            Lamp::Origins2 | Lamp::AlloyFps | Lamp::AlloyElite | Lamp::Eve => 500,
            Lamp::Royuan => 500,
            Lamp::Gear(gear) => gear.keep(),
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
        let old = |bytes: &[u8]| Write(padded(bytes, 65));
        match self {
            Lamp::Gear(gear) => gear.start(),
            Lamp::CorsairKeys { keys, .. } | Lamp::CorsairZones { keys } => {
                let app = old(&[0, 7, 5, 2, 0, 3]);
                let missing: &[u8] = match keys {
                    Mapping::None => return vec![app],
                    Mapping::Ansi | Mapping::K70 => &[
                        0x31, 0x3f, 0x41, 0x42, 0x51, 0x53, 0x55, 0x6f, 0x7e, 0x7f, 0x80, 0x81,
                    ],
                    Mapping::Iso => &[
                        0x3f, 0x41, 0x42, 0x50, 0x53, 0x55, 0x6f, 0x78, 0x7e, 0x7f, 0x80, 0x81,
                    ],
                    Mapping::K70Iso => &[
                        0x3f, 0x41, 0x42, 0x50, 0x53, 0x55, 0x6f, 0x78, 0x79, 0x7a, 0x7b, 0x7c,
                        0x7d, 0x7e, 0x7f, 0x80, 0x81,
                    ],
                };
                let ids = (0..=255u8).filter(|id| !missing.contains(id)).take(120);
                // Every key does what it's made for.
                let pairs: Vec<u8> = ids.flat_map(|id| [id, 0xc0]).collect();
                let mut all = vec![old(&[0, 7, 4, 2]), app, old(&[0, 7, 5, 8, 0, 1])];
                all.extend(
                    pairs
                        .chunks(60)
                        .map(|p| old(&[&[0, 7, 0x40, 30, 0], p].concat())),
                );
                all
            }
            Lamp::CorsairMouse => vec![old(&[0, 7, 4, 2]), old(&[0, 7, 5, 2, 0, 1])],
            Lamp::KrakenV3(_) => [&[0x40, 1, 0, 15, 8][..], &[0x40, 2, 0, 0, 255]]
                .map(|p| Write(padded(p, 15)))
                .to_vec(),
            Lamp::ApexM750 => [
                &[0, 0, 0, 0, 1, 0, 0x85][..],
                &[0, 0, 0, 0, 3, 1, 0, 255],
                &[0, 0, 0, 0, 1, 0, 0x85],
            ]
            .map(|p| Feature(padded(p, 513)))
            .to_vec(),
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
            Lamp::Gear(gear) => gear.stop(),
            Lamp::Corsair { .. } => vec![self.corsair(&[1, 3, 0, 1])],
            Lamp::Apex { start, .. } => {
                let own = if *start == Start::Always { 0x41 } else { 0x3b };
                vec![Write(padded(&[0, own], 65))]
            }
            Lamp::CorsairKeys { .. } | Lamp::CorsairZones { .. } | Lamp::CorsairMouse => {
                vec![Write(padded(&[0, 7, 4, 1], 65))]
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
            Lamp::Gear(gear) => gear.paint(colors),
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
            Lamp::CorsairKeys { .. } => {
                let mut all = vec![];
                for (channel, finish) in [(0, 1), (1, 1), (2, 2)] {
                    let values: Vec<u8> = colors.iter().map(|c| c[channel]).collect();
                    for (n, part) in (1..).zip(values.chunks(60)) {
                        let head = [0, 0x7f, n, part.len() as u8, 0];
                        all.push(Write(padded(&[&head, part].concat(), 65)));
                    }
                    let show = [0, 7, 0x28, channel as u8 + 1, 3, finish];
                    all.push(Write(padded(&show, 65)));
                }
                all
            }
            Lamp::CorsairZones { .. } => {
                vec![Write(padded(
                    &[&[0, 7, 0x25, 0, 0], &flat()[..]].concat(),
                    65,
                ))]
            }
            Lamp::CorsairMouse => {
                let leds = (0..).zip(colors).flat_map(|(i, [r, g, b])| [i, *r, *g, *b]);
                let head = [0, 7, 0x22, colors.len() as u8, 0];
                vec![Write(padded(
                    &head.into_iter().chain(leds).collect::<Vec<_>>(),
                    65,
                ))]
            }
            Lamp::AsusKeys(_) | Lamp::AsusBar => {
                let ids: Vec<u8> = match *self {
                    Lamp::AsusKeys(keys) => keys.leds().into_iter().map(|(id, _)| id).collect(),
                    _ => vec![0; colors.len()],
                };
                let leds: Vec<_> = ids.into_iter().zip(colors).collect();
                let send = |part: &[(u8, &Rgb)]| {
                    let mut p = vec![0, 0xc0, 0x81, part.len() as u8, 0];
                    p.extend(part.iter().flat_map(|(id, [r, g, b])| [*id, *r, *g, *b]));
                    [Write(padded(&p, 65)), Pause(2)]
                };
                leds.chunks(15).flat_map(send).collect()
            }
            // Never 0x50 here: that saves.
            Lamp::AsusMouse { bright, .. } => {
                zones(&|i, [r, g, b]| Write(padded(&[0, 0x51, 0x28, i, 0, 0, bright, r, g, b], 65)))
            }
            Lamp::AsusMouseLeds(_) => {
                let send = |(i, part): (u8, &[Rgb])| {
                    let head = [0, 0x51, 0x29, part.len() as u8, 0, i * 5];
                    Write(padded(&[&head, &part.concat()[..]].concat(), 65))
                };
                (0..).zip(colors.chunks(5)).map(send).collect()
            }
            Lamp::AsusSpatha => {
                vec![Feature(padded(
                    &[&[16, 0, 0xf0, 0], &flat()[..]].concat(),
                    33,
                ))]
            }
            Lamp::Kraken { mode } => {
                let [high, low] = mode.to_be_bytes();
                let color = [&[4, 0x40, 3, 0x11, 0x89], &flat()[..]].concat();
                [&color[..], &[4, 0x40, 1, high, low, 1]]
                    .map(|p| Write(padded(p, 37)))
                    .to_vec()
            }
            Lamp::KrakenV3(_) => {
                vec![Write(padded(&[&[0x40, 3, 0], &flat()[..]].concat(), 15))]
            }
            Lamp::KrakenV4 { leds, wireless } => {
                let link = if wireless { 0x80 } else { 0 };
                let head = [
                    2,
                    0,
                    0x60,
                    0,
                    0,
                    0,
                    5 + 3 * leds,
                    15,
                    3,
                    link,
                    0,
                    0,
                    0,
                    0,
                    leds - 1,
                ];
                vec![Write(padded(&[&head, &flat()[..]].concat(), 64))]
            }
            Lamp::Rival650 => {
                let color = |(i, [r, g, b]): (u8, Rgb)| {
                    let mut look = padded(&[0, 3, 0, 0, 0, 0x30, 0, 0x10, 0x27], 61);
                    look[0x17] = 1;
                    look[0x1f..0x24].copy_from_slice(&[4, r, g, b, 255]);
                    look[0x28] = 255;
                    look[0x2a] = 0x54;
                    look[0x2d..0x33].copy_from_slice(&[255, 0x54, r, g, b, 0x56]);
                    let rest: [&[u8]; 3] = [
                        &[0, 3, 0, 0x30, 0, 0x2c],
                        &[0, 5, 0, i, 255, 0, 0, 0, 0, 0x5c],
                        &[0, 0x1c, 0, 0x55, 0, 0x46],
                    ];
                    [Write(look)]
                        .into_iter()
                        .chain(rest.map(|p| Write(padded(p, 61))))
                };
                let leds = RIVAL_650.iter().map(|led| led.0);
                leds.zip(colors.iter().copied()).flat_map(color).collect()
            }
            Lamp::ApexM750 => {
                let head = [0, 0, 0, 1, 0x8e, 1, 3, 6, 0x16];
                vec![Feature(padded(&[&head, &flat()[..]].concat(), 513))]
            }
            Lamp::ApexOld => {
                let parts = colors.iter().flat_map(|[r, g, b]| [*r, *g, *b, 8]);
                let p: Vec<u8> = [0, 7, 0].into_iter().chain(parts).collect();
                vec![Write(padded(&p, 33))]
            }
            Lamp::Arctis5 => {
                let zone = |(i, [r, g, b]): (u8, Rgb)| {
                    let packets: [&[u8]; 6] = [
                        &[6, 0x81, 0x43, 1, 0x22],
                        &[6, 0x81, 0x43, 1, 0x23],
                        &[
                            6, 0x8a, 0x42, 0, 0x20, 0x41, 0, r, g, b, 255, 0x32, 0xc8, 0xc8,
                        ],
                        &[6, 0x8a, 0x42, 0, 0x20, 0x41, 8, i, 1],
                        &[6, 0x8a, 0x42, 0, 0x20, 0x60, i],
                        &[6, 0x8a, 0x42, 0, 0x20, 5],
                    ];
                    packets.map(|p| Write(padded(p, 37)))
                };
                (0..).zip(colors.iter().copied()).flat_map(zone).collect()
            }
            Lamp::Siberia => {
                let color = [&[1, 0, 0x83, 3], &flat()[..]].concat();
                [
                    &[1, 0, 0x95, 2, 0x80, 0xbf][..],
                    &[1, 0, 0x80, 2, 0x52, 0x20],
                    &color,
                    &[1, 0, 0x93, 2, 3, 0x80],
                ]
                .map(|p| Write(padded(p, 16)))
                .to_vec()
            }
            Lamp::Origins2 | Lamp::Eve => {
                let mut all = vec![Write(padded(&[0x44, 1, 4], 65))];
                all.extend((0..).zip(colors.chunks(20)).map(|(i, part)| {
                    Write(padded(&[&[0x44, 2, i, 0], &part.concat()[..]].concat(), 65))
                }));
                all
            }
            Lamp::AlloyFps | Lamp::AlloyElite => {
                let mut all = vec![];
                for channel in 0..3 {
                    let mut p = padded(&[7, 0x16, channel as u8 + 1, 0xa0], 264);
                    for ((at, _), color) in ALLOY_KEYS.iter().zip(colors) {
                        p[*at] = color[channel];
                    }
                    all.extend([Feature(p), Pause(5)]);
                }
                if *self == Lamp::AlloyElite {
                    let mut p = padded(&[7, 0x16, 4, 0xa0], 264);
                    for (at, color) in ELITE_EXTRA.iter().zip(&colors[ALLOY_KEYS.len()..]) {
                        for channel in 0..3 {
                            p[at[channel]] = color[channel];
                        }
                    }
                    all.push(Feature(p));
                }
                all
            }
            Lamp::Royuan => {
                let [r, g, b] = colors[0];
                vec![Feature(royuan(&[0x0E, r, g, b]))]
            }
            Lamp::Logitech => vec![],
        }
    }
    /// Asks an older Corsair for its layout, which is this byte of the answer: 1 is European.
    pub const LAYOUT_QUESTION: ([u8; 3], usize) = ([0, 14, 1], 0x17);
    /// This keyboard with that layout. None if it types on without knowing.
    pub fn with_layout(self, layout: u8) -> Option<Self> {
        let iso = |keys| match keys {
            Mapping::None => None,
            Mapping::K70 if layout == 1 => Some(Mapping::K70Iso),
            Mapping::Ansi if layout == 1 => Some(Mapping::Iso),
            keys => Some(keys),
        };
        match self {
            Lamp::CorsairKeys { more, keys } => {
                iso(keys).map(|keys| Lamp::CorsairKeys { more, keys })
            }
            Lamp::CorsairZones { keys } => iso(keys).map(|keys| Lamp::CorsairZones { keys }),
            _ => None,
        }
    }
}
/// Any vendor page.
pub const ANY: u16 = 0;
/// The same, and the unassigned ones some headsets use.
pub const OWN: u16 = 1;

/// What to send for a battery level, and how to read the answers.
pub struct Question {
    /// The collection to ask, as in Lamp::place.
    pub place: Option<(i32, u16)>,
    pub steps: Vec<Packet>,
    /// Whether it's the answer to what was sent. Others are something the device sent on its own.
    pub fits: fn(&[u8], &[u8]) -> bool,
    pub read: fn(&[&[u8]]) -> Option<Level>,
}
/// A number of bars out of 4 or 8 as percent.
fn bars(value: u8, most: u8) -> u8 {
    (value.min(most) as u16 * 100 / most as u16) as u8
}
impl Battery {
    /// Those asked elsewhere have none here; see devices/logitech.rs, devices/centurion.rs,
    /// devices/kraken.rs and, for the BlackShark V3, Listener in devices/battery.rs.
    pub fn question(self) -> Question {
        type Fits = fn(&[u8], &[u8]) -> bool;
        const FIRST: Fits = |_, _| true;
        let ask = |place, steps: &[&[u8]], length, fits: Fits, read| Question {
            place: Some(place),
            steps: steps.iter().map(|s| Write(padded(s, length))).collect(),
            fits,
            read,
        };
        const STATUS: &[u8] = &[0, 0xb0];
        let nova = |read| ask((3, 0xffc0), &[STATUS], 64, |_, r| r[0] == 0xb0, read);
        match self {
            Battery::Logitech | Battery::Centurion | Battery::SharkV3 | Battery::KrakenV3Pro => {
                ask((-1, ANY), &[], 0, FIRST, |_| None)
            }
            Battery::Razer(id) => Question {
                place: None,
                steps: vec![razer(id, 2, 7, 0x80, &[]), razer(id, 2, 7, 0x84, &[])],
                fits: FIRST,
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
                |s, r| Audio::Cloud2.fits(s, r),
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
                |_, r| r[0] == 12,
                |r| {
                    let value = |i: usize| r.get(i)?.get(6).copied();
                    (value(0)? == 2).then_some((value(1)?, value(2)? == 1))
                },
            ),
            Battery::CloudAlpha => ask(
                (-1, ANY),
                &[&[0x21, 0xbb, 3], &[0x21, 0xbb, 12], &[0x21, 0xbb, 11]],
                31,
                FIRST,
                |r| {
                    let value = |i: usize| r.get(i)?.get(3).copied();
                    (value(0)? != 1).then_some((value(2)?, value(1)? == 1))
                },
            ),
            Battery::CloudFlight => ask((-1, ANY), &[&[0x21, 0xff, 5]], 20, FIRST, |r| {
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
            Battery::Arctis1 => ask((3, 0xff43), &[&[6, 0x12]], 31, FIRST, |r| {
                let r = r.first()?;
                (*r.get(2)? != 1).then_some((*r.get(3)?, false))
            }),
            Battery::Arctis7 => ask((5, 0xff43), &[&[6, 0x18]], 31, FIRST, |r| {
                Some((*r.first()?.get(2)?, false))
            }),
            Battery::Arctis7Plus => nova(|r| {
                let r = r.first()?;
                (*r.get(1)? != 1).then_some((bars(*r.get(2)?, 4), *r.get(3)? == 1))
            }),
            Battery::Arctis9 => ask((0, ANY), &[&[0, 0x20]], 31, FIRST, |r| {
                let r = r.first()?;
                let level = r.get(3)?.saturating_sub(0x64);
                Some((bars(level, 0x9a - 0x64), *r.get(4)? == 1))
            }),
            Battery::ArctisPro => ask(
                (0, ANY),
                &[&[0, 0x41, 0xaa], &[0, 0x40, 0xaa]],
                31,
                FIRST,
                |r| (*r.first()?.first()? != 2).then_some((bars(*r.get(1)?.first()?, 4), false)),
            ),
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
            Battery::NovaPro => ask((4, ANY), &[&[6, 0xb0]], 31, FIRST, |r| {
                let r = r.first()?;
                let state = *r.get(15)?;
                (state != 1).then_some((bars(r[6], 8), state == 2))
            }),
            Battery::NovaElite => ask(
                (3, 0xffc0),
                &[&[1, 0xb0]],
                64,
                |_, r| r.starts_with(&[1, 0xb0]),
                |r| {
                    let r = r.first()?;
                    let state = *r.get(15)?;
                    (state != 1).then_some((r[6], state == 2))
                },
            ),
            // Left and right. One in its case may say 0.
            Battery::GameBuds => nova(|r| {
                let r = r.first()?;
                let levels = [*r.get(5)?, *r.get(6)?];
                Some((levels.into_iter().filter(|l| *l > 0).min()?, false))
            }),
            Battery::Void => ask(
                (-1, 0xffc5),
                &[&[0xc9, 0x64]],
                2,
                |_, r| r[0] == 0x64,
                |r| {
                    let r = r.first()?;
                    let state = *r.get(4)?;
                    // The top bit says that the microphone is up.
                    (state != 0).then_some((r[2] & 0x7f, state == 4 || state == 5))
                },
            ),
            Battery::Cloud3 => ask(
                (3, OWN),
                &[&[0x66, 0x82], &[0x66, 0x89], &[0x66, 0x8a]],
                62,
                |s, r| Audio::Cloud3.fits(s, r),
                |r| {
                    let known = r.first()?[2] == 1 && r.get(1)?[2..4] != [0, 0];
                    known.then_some((r[1][4], r.get(2).is_some_and(|r| r[2] == 1)))
                },
            ),
            Battery::Kingston => Question {
                place: Some((-1, ANY)),
                steps: vec![Wake(6), kingston(2, 0), kingston(3, 0)],
                fits: |s, r| Audio::Kingston.fits(s, r),
                read: |r| {
                    let cable = r.get(1).is_some_and(|r| r.get(4) == Some(&1));
                    Some((*r.first()?.get(7)?, cable))
                },
            },
            Battery::CloudAlpha2 => ask(
                Audio::CloudAlpha2.place(),
                &[&[0x52, 1], &[0x50, 2]],
                64,
                |s, r| Audio::CloudAlpha2.fits(s, r),
                |r| (r.first()?[2] == 1).then_some((r.get(1)?[2], r[1][3] == 1)),
            ),
            Battery::SharkV2 => Question {
                place: Some(Audio::SharkV2.place()),
                steps: [
                    &shark_v2_remote(true)[..],
                    &shark_v2_remote(true),
                    &[shark_v2(0x21, &[])],
                    &shark_v2_remote(true),
                    &[shark_v2(0x2a, &[])],
                    &shark_v2_remote(false),
                ]
                .concat(),
                fits: |s, r| Audio::SharkV2.fits(s, r),
                read: |r| {
                    let value = |i: usize| r.get(i).filter(|r| r[14] == 1).map(|r| r[15]);
                    Some((value(0)?, value(1) == Some(1)))
                },
            },
            Battery::SharkV3Pro => Question {
                place: Some(Audio::SharkV3Pro.place()),
                steps: vec![shark_v3(0x21, &[]), shark_v3(0x2a, &[])],
                fits: |s, r| Audio::SharkV3Pro.fits(s, r),
                read: |r| {
                    let value = |i: usize| r.get(i).filter(|r| r[12] == 1).map(|r| r[13]);
                    Some((value(0)?, value(1) == Some(1)))
                },
            },
            Battery::AstroA50 => Question {
                place: Some(Audio::AstroA50.place()),
                steps: vec![astro(6, 0x0c, &[])],
                fits: |s, r| Audio::AstroA50.fits(s, r),
                read: |r| Some((*r.first()?.get(6)?, *r[0].get(8)? != 0)),
            },
            // 255 percent while it's off.
            Battery::Inzone => Question {
                place: Some(Audio::Inzone.place()),
                steps: vec![inzone(4, &[])],
                fits: |s, r| Audio::Inzone.fits(s, r),
                read: |r| {
                    let level = *r.first()?.get(14)?;
                    (level <= 100).then_some((level, r[0][13] != 0))
                },
            },
            Battery::Maxwell => Question {
                place: Some(Audio::Maxwell.place()),
                steps: vec![maxwell(&[0xd6, 0x0c, 0])],
                fits: |s, r| Audio::Maxwell.fits(s, r),
                read: |r| Some((*r.first()?.get(11)?, false)),
            },
            Battery::Virtuoso => ask(
                (-1, 0xff42),
                &[&[2, 9, 2, 15], &[2, 9, 2, 16]],
                64,
                |_, r| r[0] == 1,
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
    fn bytes(p: &Packet) -> &[u8] {
        match p {
            Write(b) | Feature(b) => b,
            p => panic!("{p:?}"),
        }
    }
    fn frames(l: Lamp, color: Rgb) -> Vec<Packet> {
        let sent = l.paint(0, &vec![color; l.leds().len()]);
        sent.into_iter()
            .filter(|p| !matches!(p, Pause(_)))
            .collect()
    }
    #[test]
    fn older_corsair_frames() {
        let kit = |more, keys| Lamp::CorsairKeys { more, keys };
        // Reds, greens, blues: three blocks each, then a packet that shows them.
        let sent = frames(kit(false, Mapping::None), SEA);
        assert_eq!(sent.len(), 12);
        assert_eq!(bytes(&sent[0])[..7], [0, 0x7f, 1, 60, 0, 1, 1]);
        assert_eq!(bytes(&sent[2])[..5], [0, 0x7f, 3, 24, 0]);
        assert_eq!(bytes(&sent[2])[28..30], [1, 0]);
        assert_eq!(bytes(&sent[3])[..6], [0, 7, 0x28, 1, 3, 1]);
        assert_eq!(bytes(&sent[4])[5], 2);
        assert_eq!(bytes(&sent[11])[..6], [0, 7, 0x28, 3, 3, 2]);
        let sent = frames(kit(true, Mapping::Ansi), SEA);
        assert_eq!(bytes(&sent[2])[3], 48);
        // Escape, F12 and the number pad's 9.
        let xs = kit(false, Mapping::None).leds();
        assert!(xs[0] == 0.0 && xs[6] > 0.6 && xs[33] > 0.9);

        // Only keyboards that would stop typing get told what their keys do.
        let start = kit(false, Mapping::None).start();
        assert_eq!(start.len(), 1);
        assert_eq!(bytes(&start[0])[..6], [0, 7, 5, 2, 0, 3]);
        let keys = |m| -> Vec<u8> {
            let start = kit(false, m).start();
            assert_eq!(bytes(&start[0])[..4], [0, 7, 4, 2]);
            assert_eq!(bytes(&start[2])[..6], [0, 7, 5, 8, 0, 1]);
            assert_eq!(start.len(), 7);
            let pairs = start[3..].iter().flat_map(|p| {
                assert_eq!(bytes(p)[..5], [0, 7, 0x40, 30, 0]);
                bytes(p)[5..].chunks(2)
            });
            pairs
                .map(|k| {
                    assert_eq!(k[1], 0xc0);
                    k[0]
                })
                .collect()
        };
        let ansi = keys(Mapping::Ansi);
        assert_eq!((ansi.len(), ansi[0], ansi[0x31]), (120, 0, 0x32));
        assert!(ansi.contains(&0x50) && !ansi.contains(&0x51));
        let iso = keys(Mapping::Iso);
        assert!(iso.contains(&0x31) && !iso.contains(&0x50));
        assert_eq!(keys(Mapping::K70), ansi);
        let iso = keys(Mapping::K70Iso);
        assert!(iso.contains(&0x77) && !iso.contains(&0x79) && iso[119] == 0x88);
        assert_eq!(
            bytes(&kit(false, Mapping::Ansi).stop()[0])[..4],
            [0, 7, 4, 1]
        );

        let zones = Lamp::CorsairZones {
            keys: Mapping::Ansi,
        };
        assert_eq!(zones.start().len(), 7);
        assert_eq!(
            bytes(&frames(zones, SEA)[0])[..9],
            [0, 7, 0x25, 0, 0, 1, 2, 3, 1]
        );
        assert_eq!(
            bytes(&Lamp::CorsairMouse.start()[1])[..6],
            [0, 7, 5, 2, 0, 1]
        );
        let sent = frames(Lamp::CorsairMouse, SEA);
        assert_eq!(
            bytes(&sent[0])[..13],
            [0, 7, 0x22, 15, 0, 0, 1, 2, 3, 1, 1, 2, 3]
        );
        // The layout is only asked where it matters.
        assert_eq!(
            kit(false, Mapping::K70).with_layout(1),
            Some(kit(false, Mapping::K70Iso))
        );
        assert_eq!(
            kit(true, Mapping::Ansi).with_layout(1),
            Some(kit(true, Mapping::Iso))
        );
        assert_eq!(
            kit(true, Mapping::Ansi).with_layout(0),
            Some(kit(true, Mapping::Ansi))
        );
        assert_eq!(kit(true, Mapping::None).with_layout(1), None);
    }
    #[test]
    fn asus_frames() {
        let sent = frames(Lamp::AsusKeys(AsusKeys::Falchion), SEA);
        assert_eq!(sent.len(), 5);
        // Numbered down the columns, eight to each.
        assert_eq!(
            bytes(&sent[0])[..13],
            [0, 0xc0, 0x81, 15, 0, 0, 1, 2, 3, 1, 1, 2, 3]
        );
        assert_eq!(bytes(&sent[0])[5 + 4 * 5], 8);
        assert_eq!(bytes(&sent[4])[3], 10);
        let xs = Lamp::AsusKeys(AsusKeys::Falchion).leds();
        assert_eq!((xs.len(), xs[0], xs[69]), (70, 0.0, 1.0));
        let sent = frames(Lamp::AsusBar, SEA);
        assert_eq!(
            bytes(&sent[0])[..13],
            [0, 0xc0, 0x81, 5, 0, 0, 1, 2, 3, 0, 1, 2, 3]
        );
        let mouse = Lamp::AsusMouse {
            zones: 3,
            bright: 100,
            interface: 2,
        };
        assert_eq!(mouse.place(), Some(&[(2, 0xff01)][..]));
        let sent = frames(mouse, SEA);
        assert_eq!(sent.len(), 3);
        assert_eq!(
            bytes(&sent[2])[..11],
            [0, 0x51, 0x28, 2, 0, 0, 100, 1, 2, 3, 0]
        );
        let sent = frames(Lamp::AsusMouseLeds(9), SEA);
        assert_eq!(bytes(&sent[0])[..9], [0, 0x51, 0x29, 5, 0, 0, 1, 2, 3]);
        assert_eq!(bytes(&sent[1])[..9], [0, 0x51, 0x29, 4, 0, 5, 1, 2, 3]);
        assert_eq!(
            bytes(&frames(Lamp::AsusSpatha, SEA)[0])[..8],
            [0x10, 0, 0xf0, 0, 1, 2, 3, 1]
        );
    }
    #[test]
    fn razer_headset_frames() {
        let kraken = frames(Lamp::Kraken { mode: 0x172d }, SEA);
        assert_eq!(bytes(&kraken[0])[..9], [4, 0x40, 3, 0x11, 0x89, 1, 2, 3, 0]);
        assert_eq!(bytes(&kraken[1])[..7], [4, 0x40, 1, 0x17, 0x2d, 1, 0]);
        assert_eq!(bytes(&kraken[0]).len(), 37);
        let v3 = Lamp::KrakenV3(4);
        assert_eq!(bytes(&v3.start()[0])[..6], [0x40, 1, 0, 0x0f, 8, 0]);
        assert_eq!(bytes(&v3.start()[1])[..6], [0x40, 2, 0, 0, 255, 0]);
        assert_eq!(
            bytes(&frames(v3, SEA)[0]),
            [0x40, 3, 0, 1, 2, 3, 1, 2, 3, 1, 2, 3, 1, 2, 3]
        );
        let v4 = frames(
            Lamp::KrakenV4 {
                leds: 9,
                wireless: true,
            },
            SEA,
        );
        assert_eq!(bytes(&v4[0]).len(), 64);
        assert_eq!(bytes(&v4[0])[..10], [2, 0, 0x60, 0, 0, 0, 32, 15, 3, 0x80]);
        assert_eq!(bytes(&v4[0])[10..19], [0, 0, 0, 0, 8, 1, 2, 3, 1]);
    }
    #[test]
    fn more_steelseries_and_hyperx_frames() {
        let sent = frames(Lamp::Rival650, SEA);
        assert_eq!((sent.len(), bytes(&sent[0]).len()), (32, 61));
        assert_eq!(bytes(&sent[0])[..9], [0, 3, 0, 0, 0, 0x30, 0, 0x10, 0x27]);
        assert_eq!(bytes(&sent[0])[0x1f..0x24], [4, 1, 2, 3, 255]);
        assert_eq!(bytes(&sent[0])[0x2f..0x33], [1, 2, 3, 0x56]);
        assert_eq!(bytes(&sent[1])[..6], [0, 3, 0, 0x30, 0, 0x2c]);
        assert_eq!(
            bytes(&sent[2])[..10],
            [0, 5, 0, 0x11, 255, 0, 0, 0, 0, 0x5c]
        );
        assert_eq!(bytes(&sent[3])[..6], [0, 0x1c, 0, 0x55, 0, 0x46]);
        assert_eq!(bytes(&sent[6])[3], 0x10);
        let sent = frames(Lamp::ApexM750, SEA);
        assert_eq!(Lamp::ApexM750.start().len(), 3);
        assert_eq!(bytes(&sent[0]).len(), 513);
        assert_eq!(bytes(&sent[0])[3..12], [1, 0x8e, 1, 3, 6, 0x16, 1, 2, 3]);
        assert_eq!(
            bytes(&frames(Lamp::ApexOld, SEA)[0])[..8],
            [0, 7, 0, 1, 2, 3, 8, 1]
        );
        let sent = frames(Lamp::Arctis5, SEA);
        assert_eq!((sent.len(), bytes(&sent[0]).len()), (12, 37));
        assert_eq!(
            bytes(&sent[2])[..14],
            [6, 0x8a, 0x42, 0, 0x20, 0x41, 0, 1, 2, 3, 255, 0x32, 0xc8, 0xc8]
        );
        assert_eq!(
            bytes(&sent[9])[..9],
            [6, 0x8a, 0x42, 0, 0x20, 0x41, 8, 1, 1]
        );
        let sent = frames(Lamp::Siberia, SEA);
        assert_eq!(bytes(&sent[2])[..8], [1, 0, 0x83, 3, 1, 2, 3, 0]);
        assert_eq!((sent.len(), bytes(&sent[0]).len()), (4, 16));

        let sent = frames(Lamp::Origins2, SEA);
        assert_eq!(bytes(&sent[0])[..4], [0x44, 1, 4, 0]);
        assert_eq!(bytes(&sent[4])[..7], [0x44, 2, 3, 0, 1, 2, 3]);
        assert_eq!((sent.len(), bytes(&sent[4])[4 + 14 * 3]), (5, 0));
        assert_eq!(frames(Lamp::Eve, SEA).len(), 2);
        let sent = frames(Lamp::AlloyFps, SEA);
        assert_eq!((sent.len(), bytes(&sent[0]).len()), (3, 264));
        assert_eq!(bytes(&sent[1])[..9], [7, 0x16, 2, 0xa0, 0, 0, 0, 0, 2]);
        assert_eq!(bytes(&sent[1])[0x1f], 0);
        let sent = frames(Lamp::AlloyElite, SEA);
        assert_eq!(bytes(&sent[3])[..10], [7, 0x16, 4, 0xa0, 0, 0, 0, 0, 1, 1]);
        assert_eq!(
            (sent.len(), bytes(&sent[3])[0x29], bytes(&sent[3])[0x39]),
            (4, 2, 3)
        );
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
    fn royuan_frames() {
        // As the maker's own program sends them.
        let live = [7, 21, 4, 4, 0, 0xFA, 0xFF, 0xFA];
        assert_eq!(
            royuan(&live)[..10],
            [0, 7, 21, 4, 4, 0, 0xFA, 0xFF, 0xFA, 0xE8]
        );
        let red = Lamp::Royuan.paint(1, &[[255, 0, 0]]);
        assert_eq!(red.len(), 1);
        assert_eq!(bytes(&red[0])[..9], [0, 0x0E, 0xFF, 0, 0, 0, 0, 0, 0xF2]);
        assert_eq!((bytes(&red[0]).len(), Lamp::Royuan.leds().len()), (65, 1));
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
        // The number of its reports is 0, which Windows wants in front.
        assert_eq!(
            Battery::ArctisPro.question().steps,
            [&[0, 0x41, 0xaa], &[0, 0x40, 0xaa]].map(|p| Write(padded(p, 31)))
        );
        let mut elite = [0; 64];
        (elite[0], elite[1], elite[6], elite[15]) = (1, 0xb0, 80, 8);
        assert_eq!(ask(Battery::NovaElite, &[&elite]), Some((80, false)));
        elite[15] = 1;
        assert_eq!(ask(Battery::NovaElite, &[&elite]), None);
        // The emptier earbud, of those that are out of the case.
        let buds = |left, right| ask(Battery::GameBuds, &[&[0xb0, 0, 0, 3, 3, left, right]]);
        assert_eq!(buds(70, 65), Some((65, false)));
        assert_eq!(buds(70, 0), Some((70, false)));
        assert_eq!(buds(0, 0), None);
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
        // Answers with something at some places.
        let r = |all: &[(usize, u8)]| {
            let mut r = [0; 64];
            all.iter().for_each(|&(at, value)| r[at] = value);
            r
        };
        let on = r(&[(0, 0x66), (1, 0x82), (2, 1)]);
        let level = r(&[(1, 0x89), (2, 0x0f), (4, 65)]);
        let cable = r(&[(1, 0x8a), (2, 1)]);
        assert_eq!(
            ask(Battery::Cloud3, &[&on, &level, &cable]),
            Some((65, true))
        );
        assert_eq!(ask(Battery::Cloud3, &[&r(&[]), &level, &cable]), None);
        assert_eq!(ask(Battery::Cloud3, &[&on, &r(&[(4, 65)]), &cable]), None);
        let kingston = [r(&[(7, 80)]), r(&[(4, 1)])];
        assert_eq!(
            ask(Battery::Kingston, &[&kingston[0], &kingston[1]]),
            Some((80, true))
        );
        let on = |on| r(&[(0, 0x53), (1, 1), (2, on)]);
        let level = r(&[(0, 0x51), (1, 2), (2, 90), (3, 1)]);
        assert_eq!(
            ask(Battery::CloudAlpha2, &[&on(1), &level]),
            Some((90, true))
        );
        assert_eq!(ask(Battery::CloudAlpha2, &[&on(0), &level]), None);
        let shark = |at: usize, value| r(&[(at - 1, 1), (at, value)]);
        assert_eq!(
            ask(Battery::SharkV2, &[&shark(15, 70), &shark(15, 1)]),
            Some((70, true))
        );
        assert_eq!(ask(Battery::SharkV2, &[&r(&[(15, 70)])]), None);
        assert_eq!(
            ask(Battery::SharkV3Pro, &[&shark(13, 70), &shark(13, 0)]),
            Some((70, false))
        );
        assert_eq!(
            ask(Battery::AstroA50, &[&r(&[(6, 55), (8, 1)])]),
            Some((55, true))
        );
        assert_eq!(ask(Battery::Inzone, &[&r(&[(14, 45)])]), Some((45, false)));
        // It's off.
        assert_eq!(ask(Battery::Inzone, &[&r(&[(14, 0xff)])]), None);
        assert_eq!(ask(Battery::Maxwell, &[&r(&[(11, 85)])]), Some((85, false)));
        // They only take what fits.
        let q = Battery::Inzone.question();
        let Write(sent) = &q.steps[0] else { panic!() };
        assert_eq!(
            sent[..13],
            [2, 12, 1, 0, 0xfc, 8, 0x96, 0xc3, 0x41, 4, 1, 4, 1]
        );
        assert!(!(q.fits)(sent, &r(&[])));
        // A reply that is too short is no answer.
        assert_eq!(ask(Battery::Nova7, &[&[0xb0]]), None);
        assert_eq!(ask(Battery::Nova7, &[]), None);
    }
}
