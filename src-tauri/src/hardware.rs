//! The supported hardware. The lists are in support/, one file per kind, so another model that works
//! like one of these only needs an entry there. HARDWARE.md has the steps.
use crate::{
    audio::{Audio, Setting},
    devices::royuan,
    model::Model,
    peripherals::{Battery, Lamp},
    tuning::Tuner,
};
use hidapi::{DeviceInfo, HidApi};
use serde::{Deserialize, Deserializer};
use std::sync::LazyLock;

/// Vendor and product, written "258A:2023".
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(try_from = "String")]
pub struct Id(pub u16, pub u16);
impl TryFrom<String> for Id {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        let part = |x: &str| u16::from_str_radix(x, 16).ok();
        s.split_once(':')
            .and_then(|(v, p)| Some(Id(part(v)?, part(p)?)))
            .ok_or(format!("{s} isn't an ID like 258A:2023"))
    }
}
impl Id {
    pub fn is(self, d: &DeviceInfo) -> bool {
        (d.vendor_id(), d.product_id()) == (self.0, self.1)
    }
    fn here(self, api: &HidApi) -> bool {
        api.device_list().any(|d| self.is(d))
    }
    /// The way NVAPI reports a PCI ID.
    pub fn pci(self) -> u32 {
        (self.1 as u32) << 16 | self.0 as u32
    }
}
/// A mouse, headset or keyboard.
#[derive(Debug, Deserialize)]
pub struct Device {
    pub brand: String,
    pub name: String,
    /// Every way it shows up. For mice with their own page: the cable, then the receiver.
    /// Empty for Logitech, whose devices say what they are.
    pub usb: Vec<Id>,
    /// Many keyboards of different brands share a USB ID, but each says which board it has.
    #[serde(default)]
    pub boards: Vec<u32>,
    /// The app has all its settings, not only lights and battery: a mouse with the Glorious
    /// (Sinowealth) protocol, a headset with the Razer Barracuda one or a HyperX Alloy keyboard.
    #[serde(default)]
    pub full: bool,
    pub light: Option<Lamp>,
    pub battery: Option<Battery>,
    /// How a headset takes its settings, and which it has.
    pub audio: Option<Audio>,
    #[serde(default)]
    pub can: Vec<Setting>,
    /// How a mouse or keyboard takes DPI, polling rate, buttons and keys.
    pub tune: Option<Tuner>,
    pub connection: Option<String>,
    /// Battery life the maker promises.
    #[serde(rename = "ratedHours")]
    pub hours: Option<u16>,
}
impl Device {
    /// Whether it's plugged in. `boards` is from `royuan::boards`.
    pub fn here(&self, api: &HidApi, boards: &[(String, u32)]) -> bool {
        if self.boards.is_empty() {
            self.usb.iter().any(|id| id.here(api))
        } else {
            boards.iter().any(|b| self.boards.contains(&b.1))
        }
    }
    pub fn model(&self) -> Model {
        Model {
            brand: self.brand.clone(),
            name: self.name.clone(),
            connection: self.connection.clone(),
            hours: self.hours,
            full: self.full,
            battery: self.battery.is_some(),
            tunes: self.tune.is_some(),
            ..Default::default()
        }
    }
}
/// How a motherboard's lighting chip is driven.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoardChip {
    /// Gigabyte RGB Fusion 2.
    Fusion2,
    /// MSI Mystic Light, by the length of its settings.
    Mystic162,
    Mystic185,
    Mystic761,
    /// ASUS Aura.
    Aura,
    /// ASRock Polychrome.
    Polychrome,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Board {
    pub brand: String,
    /// As Windows reports it. Boards share chips but not zones, so this must match exactly.
    pub name: String,
    pub chip: BoardChip,
    /// Which of Gigabyte's chips this entry is for; some boards came with either of two.
    #[serde(default)]
    pub usb: Option<Id>,
    /// Name, and index in the chip. Empty for ASUS and ASRock, whose chips tell.
    pub zones: Vec<(String, u8)>,
    /// LEDs in board lights 1 and 2 of the newer MSI boards.
    #[serde(default)]
    pub pipes: [u8; 2],
}
/// How a graphics card's lighting chip is driven.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardChip {
    /// Gigabyte RGB Fusion, one byte at a time, and the same with longer commands.
    Fusion2,
    Fusion2Long,
    /// Fusion 2, with a zone in each command.
    Fusion2Zones,
    /// Gigabyte's RTX 50 cards.
    Blackwell,
    /// MSI up to the RTX 30 cards, and since.
    Msi,
    Msi2,
    /// ASUS Aura up to the RTX 20 and RX 5000 cards, and since.
    Aura,
    Ene,
    Asrock,
    Colorful,
    /// The same with a color for each LED.
    Colorful2,
    ColorfulTuring,
    /// EVGA's GTX 10, 1080 Ti, RTX 20 and RTX 30 cards.
    Evga1,
    EvgaGp102,
    Evga2,
    Evga3,
    Galax1,
    Galax2,
    Manli,
    /// Palit and Gainward up to the GTX 10 cards, and since. Some PNY cards have the second.
    Palit1,
    Palit2,
    Pny,
    /// `zones` is how many LEDs its arrow has.
    PnyEpicX,
    /// PowerColor Red Devil up to the RX 6000 cards, and since.
    RedDevil1,
    RedDevil2,
    /// Sapphire Nitro Glow up to the RX 500 cards, and since.
    Sapphire1,
    Sapphire3,
    ZotacTuring,
    /// Zotac's RTX 30 and 40, and RTX 50 cards.
    Zotac2,
    ZotacBlackwell,
}
#[derive(Debug, Deserialize)]
pub struct Card {
    pub brand: String,
    pub name: String,
    pub pci: Id,
    pub subsystem: Id,
    /// The light's I2C address, in hex.
    #[serde(deserialize_with = "hex")]
    pub address: u8,
    pub chip: CardChip,
    #[serde(default)]
    pub zones: u8,
}
fn hex<'de, D: Deserializer<'de>>(d: D) -> Result<u8, D::Error> {
    u8::from_str_radix(&String::deserialize(d)?, 16).map_err(serde::de::Error::custom)
}
/// The tests read the lists, so a mistake in one fails there and not on someone's PC.
macro_rules! list {
    ($name:ident, $kind:ty, $file:literal) => {
        pub static $name: LazyLock<Vec<$kind>> = LazyLock::new(|| {
            serde_json::from_str(include_str!(concat!("../../support/", $file))).expect($file)
        });
    };
}
list!(MICE, Device, "mice.json");
list!(HEADSETS, Device, "headsets.json");
list!(KEYBOARDS, Device, "keyboards.json");
list!(ACCESSORIES, Device, "accessories.json");
list!(COOLING, Device, "cooling.json");
list!(BOARDS, Board, "motherboards.json");
list!(CARDS, Card, "graphics-cards.json");

/// Those that are plugged in: the ones the app has all settings of, or the others, with a battery
/// first.
pub fn plugged_all(list: &'static [Device], full: bool, api: &HidApi) -> Vec<&'static Device> {
    let boards = royuan::boards(api);
    let here = |d: &&Device| d.full == full && d.here(api, &boards);
    let mut list: Vec<_> = list.iter().filter(here).collect();
    list.sort_by_key(|d| d.battery.is_none());
    list
}
pub fn plugged(list: &'static [Device], full: bool, api: &HidApi) -> Option<&'static Device> {
    plugged_all(list, full, api).first().copied()
}
/// Every device of every list.
pub fn devices() -> impl Iterator<Item = &'static Device> {
    let lists = [&*KEYBOARDS, &*MICE, &*HEADSETS, &*ACCESSORIES, &*COOLING];
    lists.into_iter().flatten()
}
/// Every brand in the lists.
pub fn brands() -> Vec<&'static str> {
    let mut list: Vec<&str> = devices().map(|d| &d.brand[..]).collect();
    list.extend(CARDS.iter().map(|c| &c.brand[..]));
    list.sort();
    list.dedup();
    list
}
/// This PC's motherboard, if the app can light it. Several entries if it came with different chips.
pub fn boards() -> &'static [Board] {
    static HERE: LazyLock<Vec<Board>> = LazyLock::new(|| {
        let text = |value| bios(value).unwrap_or_default();
        boards_named(&text("BaseBoardManufacturer"), &text("BaseBoardProduct"))
    });
    &HERE
}
fn boards_named(maker: &str, name: &str) -> Vec<Board> {
    let (maker, name) = (maker.to_lowercase(), name.trim());
    // Any ASUS or ASRock board with their USB lighting chip works: the chip says what it has.
    for (brand, chip) in [("ASUS", BoardChip::Aura), ("ASRock", BoardChip::Polychrome)] {
        if maker.contains(&brand.to_lowercase()) && !name.is_empty() {
            return vec![Board {
                brand: brand.into(),
                name: name.into(),
                chip,
                usb: None,
                zones: vec![],
                pipes: [0; 2],
            }];
        }
    }
    BOARDS.iter().filter(|b| b.name == name).cloned().collect()
}
/// What Windows knows about the motherboard.
pub fn bios(value: &str) -> Option<String> {
    registry("HARDWARE\\DESCRIPTION\\System\\BIOS", value)
}
pub fn registry(key: &str, value: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::*;
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let mut text = [0u16; 128];
    let mut bytes = size_of_val(&text) as u32;
    let result = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            wide(key).as_ptr(),
            wide(value).as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            text.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    let end = text.iter().position(|&c| c == 0)?;
    (result == 0).then(|| String::from_utf16_lossy(&text[..end]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lists_are_valid() {
        assert_eq!(
            MICE.iter().find(|m| m.full).unwrap().usb[1],
            Id(0x258a, 0x2023)
        );
        let card = CARDS
            .iter()
            .find(|c| c.name == "RTX 3070 Eagle OC")
            .unwrap();
        assert_eq!((card.pci.pci(), card.address), (0x2484_10de, 0x63));
        for b in BOARDS.iter() {
            assert!(
                !b.zones.is_empty() && b.zones.len() <= crate::model::ZONES,
                "{}",
                b.name
            );
            let valid = |at: u8| match b.chip {
                // 0-7 and 8-10 are the zones the chip has; see board_zone.
                BoardChip::Fusion2 => at <= 10 && b.usb.is_some(),
                BoardChip::Mystic162 => at % 10 == 1 && at <= 151,
                BoardChip::Mystic185 => [1, 11, 21, 31, 42, 53, 74, 134, 174].contains(&at),
                BoardChip::Mystic761 => [0, 1, 2, 3, 4, 6, 9].contains(&at),
                _ => false,
            };
            assert!(b.zones.iter().all(|z| valid(z.1)), "{}", b.name);
        }
        for (i, c) in CARDS.iter().enumerate() {
            let zoned = matches!(
                c.chip,
                CardChip::Blackwell | CardChip::PnyEpicX | CardChip::ZotacBlackwell
            );
            assert_eq!(c.zones > 0, zoned, "{}", c.name);
            assert!((8..0x78).contains(&c.address), "{}", c.name);
            let same = |o: &Card| {
                (o.pci, o.subsystem, o.address, o.chip) == (c.pci, c.subsystem, c.address, c.chip)
            };
            assert!(!CARDS[..i].iter().any(same), "{} is listed twice", c.name);
        }
        assert!(Id::try_from("258A".to_string()).is_err());
        let (mut seen, mut numbers) = (vec![], vec![]);
        for d in devices() {
            let asks = d.light == Some(Lamp::Logitech) || d.battery == Some(Battery::Logitech);
            assert_eq!(d.usb.is_empty(), asks, "{}", d.name);
            assert!(
                d.full || d.light.is_some() || d.battery.is_some() || d.audio.is_some(),
                "{}",
                d.name
            );
            assert_eq!(!d.boards.is_empty(), d.light == Some(Lamp::Royuan));
            for number in &d.boards {
                assert!(!numbers.contains(number), "{number} is listed twice");
                numbers.push(*number);
            }
            for id in &d.usb {
                let same = seen
                    .iter()
                    .any(|(other, board)| other == id && (d.boards.is_empty() || !board));
                assert!(!same, "{id:?} is listed twice");
                seen.push((*id, !d.boards.is_empty()));
            }
            // Every packet can be made, and has a size the device takes.
            if let Some(lamp) = d.light {
                lamp.paint(1, &vec![[1, 2, 3]; lamp.leds().len()]);
            }
        }
    }
    /// Prints what the app recognizes on this PC. Sends nothing to any device:
    /// cargo test this_pc -- --ignored --nocapture
    #[test]
    #[ignore]
    fn this_pc() {
        let api = HidApi::new().unwrap();
        for list in [&*MICE, &HEADSETS, &KEYBOARDS, &ACCESSORIES, &COOLING] {
            for full in [true, false] {
                println!(
                    "{:?}",
                    plugged(list, full, &api).map(|d| (&d.brand, &d.name))
                );
            }
        }
        println!("{:?}: {:?}", bios("BaseBoardProduct"), boards());
        println!("{:?}", crate::gpu::Light::detect().map(|c| &c.name));
    }
    /// Boards use the same chips with other zones, so the USB ID isn't enough.
    #[test]
    fn only_known_boards_are_controlled() {
        let zones = |maker, name| {
            let list = boards_named(maker, name);
            list.first().map(|b| (b.chip, b.zones.len()))
        };
        let gigabyte = "Gigabyte Technology Co., Ltd.";
        assert_eq!(
            zones(gigabyte, "Z890 EAGLE WIFI7 PLUS "),
            Some((BoardChip::Fusion2, 6))
        );
        assert_eq!(zones(gigabyte, "Z890 EAGLE WIFI99"), None);
        assert_eq!(zones(gigabyte, ""), None);
        let msi = "Micro-Star International Co., Ltd.";
        assert_eq!(
            zones(msi, "MAG B850 TOMAHAWK WIFI (MS-7E53)").map(|b| b.0),
            Some(BoardChip::Mystic761)
        );
        assert_eq!(
            zones("ASUSTeK COMPUTER INC.", "ROG STRIX B650E-F GAMING WIFI"),
            Some((BoardChip::Aura, 0))
        );
        assert_eq!(
            zones("ASRock", "X670E Taichi").map(|b| b.0),
            Some(BoardChip::Polychrome)
        );
        assert_eq!(zones("ASRock", " "), None);
    }
}
