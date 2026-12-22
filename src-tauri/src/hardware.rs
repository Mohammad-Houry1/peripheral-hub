//! The supported hardware. The list is src/hardware.json, which the dashboard reads too, so another
//! model that works like one of these only needs an entry there. HARDWARE.md has the steps.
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
#[derive(Deserialize)]
pub struct Hardware {
    pub mouse: Vec<Mouse>,
    pub headset: Vec<Usb>,
    pub keyboard: Vec<Usb>,
    pub board: Vec<Board>,
    pub gpu: Vec<Card>,
}
/// A mouse that speaks the Glorious (Sinowealth) protocol.
#[derive(Deserialize)]
pub struct Mouse {
    pub brand: String,
    pub name: String,
    pub wired: Id,
    pub wireless: Id,
}
/// A headset that speaks the Razer Barracuda protocol, or a keyboard that speaks the HyperX Alloy one.
#[derive(Deserialize)]
pub struct Usb {
    pub brand: String,
    pub name: String,
    pub usb: Id,
}
/// A Gigabyte motherboard with the IT5711 lighting chip.
#[derive(Debug, Deserialize)]
pub struct Board {
    /// As Windows reports it. Boards share the chip but not the zones, so this must match exactly.
    pub name: String,
    pub zones: Vec<BoardZone>,
}
#[derive(Debug, Deserialize)]
pub struct BoardZone {
    /// The zone's index in the chip.
    pub led: u8,
}
/// A Gigabyte graphics card with an RGB Fusion 2 light.
#[derive(Deserialize)]
pub struct Card {
    pub name: String,
    pub pci: Id,
    pub subsystem: Id,
    /// The light's I2C address, in hex.
    #[serde(deserialize_with = "hex")]
    pub address: u8,
}
fn hex<'de, D: Deserializer<'de>>(d: D) -> Result<u8, D::Error> {
    u8::from_str_radix(&String::deserialize(d)?, 16).map_err(serde::de::Error::custom)
}
/// The tests read the list, so a mistake in it fails there and not on someone's PC.
pub static HARDWARE: LazyLock<Hardware> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../src/hardware.json")).expect("hardware.json")
});

/// The first listed mouse that is plugged in, by cable or receiver.
pub fn mouse(api: &HidApi) -> Option<&'static Mouse> {
    let mut list = HARDWARE.mouse.iter();
    list.find(|m| m.wired.here(api) || m.wireless.here(api))
}
/// The first of these headsets or keyboards that is plugged in.
pub fn usb(list: &'static [Usb], api: &HidApi) -> Option<&'static Usb> {
    list.iter().find(|u| u.usb.here(api))
}
/// This PC's motherboard, if its zones are known.
pub fn board() -> Option<&'static Board> {
    static BOARD: LazyLock<Option<&'static Board>> =
        LazyLock::new(|| board_named(&board_name().unwrap_or_default()));
    *BOARD
}
fn board_named(name: &str) -> Option<&'static Board> {
    HARDWARE.board.iter().find(|b| b.name == name.trim())
}
fn board_name() -> Option<String> {
    use windows_sys::Win32::System::Registry::*;
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let mut text = [0u16; 128];
    let mut bytes = size_of_val(&text) as u32;
    let result = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            wide("HARDWARE\\DESCRIPTION\\System\\BIOS").as_ptr(),
            wide("BaseBoardProduct").as_ptr(),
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
    fn list_is_valid() {
        let h = &*HARDWARE;
        assert_eq!(h.mouse[0].wireless, Id(0x258a, 0x2023));
        assert_eq!(h.gpu[0].pci.pci(), 0x2484_10de);
        assert_eq!(h.gpu[0].address, 0x63);
        for b in &h.board {
            // 0-7 and 8-10 are the zones the chip has; see board_zone.
            assert!(
                !b.zones.is_empty() && b.zones.iter().all(|z| z.led <= 10),
                "{}",
                b.name
            );
        }
        assert!(Id::try_from("258A".to_string()).is_err());
    }
    /// Prints what the app recognizes on this PC. Sends nothing to any device:
    /// cargo test this_pc -- --ignored --nocapture
    #[test]
    #[ignore]
    fn this_pc() {
        let api = HidApi::new().unwrap();
        println!("mouse: {:?}", mouse(&api).map(|m| &m.name));
        println!(
            "headset: {:?}",
            usb(&HARDWARE.headset, &api).map(|u| &u.name)
        );
        println!(
            "keyboard: {:?}",
            usb(&HARDWARE.keyboard, &api).map(|u| &u.name)
        );
        println!("board: {:?}, listed: {}", board_name(), board().is_some());
        println!("gpu: {:?}", crate::gpu::Light::detect().map(|c| &c.name));
    }
    /// Other boards use the same chip with other zones, so its USB ID isn't enough.
    #[test]
    fn only_listed_boards_are_controlled() {
        assert!(board_named("Z890 EAGLE WIFI7 PLUS ").is_some());
        for other in ["Z890 EAGLE WIFI7", "X870E AORUS MASTER", ""] {
            assert!(board_named(other).is_none(), "{other}");
        }
    }
}
