//! What's in this PC and what the app makes of it, as text to send when something isn't recognized.
//! No serial numbers, paths or user names, and no Bluetooth devices: those can have a person's name.
use crate::{
    devices::{hid::*, royuan, Snapshot},
    gpu,
    hardware::{self, Id, BOARDS},
    ram,
};
use hidapi::{BusType, HidApi};
use windows_sys::Win32::Graphics::Gdi::{EnumDisplayDevicesW, DISPLAY_DEVICEW};

/// One part of a USB device.
#[derive(Clone, PartialEq)]
struct Part {
    id: (u16, u16),
    name: String,
    interface: i32,
    page: u16,
    usage: u16,
    /// Bytes in its input, output and feature reports.
    sizes: [u16; 3],
}
const UNKNOWN: &str = "not in the list";
fn known(id: (u16, u16)) -> String {
    let id = Id(id.0, id.1);
    if let Some(d) = hardware::devices().find(|d| d.usb.contains(&id)) {
        if d.boards.is_empty() {
            format!("{} {}", d.brand, d.name)
        } else {
            "one of many keyboards, see its board number".into()
        }
    } else if BOARDS.iter().any(|b| b.usb == Some(id)) {
        "motherboard lights".into()
    } else if id.0 == 0x046D {
        "Logitech, asked by the app".into()
    } else {
        UNKNOWN.into()
    }
}
fn usb(parts: &[Part]) -> String {
    let mut parts = parts.to_vec();
    parts.sort_by_key(|p| (p.id, p.interface, p.page, p.usage));
    parts.dedup();
    let mut text = String::new();
    let mut last = None;
    for p in &parts {
        if last.replace(p.id) != Some(p.id) {
            let (vendor, product) = p.id;
            let known = known(p.id);
            text += &format!("{vendor:04X}:{product:04X} {}: {known}\n", p.name);
        }
        let [input, output, feature] = p.sizes;
        text += &format!(
            "  interface {}, page {:04X}, usage {:04X}, sizes {input}/{output}/{feature}\n",
            p.interface, p.page, p.usage
        );
    }
    text
}
fn card(name: &str, pnp: &str) -> String {
    let Some((device, sub)) = gpu::pnp_ids(pnp.as_bytes()) else {
        return String::new();
    };
    let id = |x: u32| format!("{:04X}:{:04X}", x & 0xFFFF, x >> 16);
    let known = gpu::listed(device, sub).next();
    let known = known.map_or(UNKNOWN.into(), |c| format!("{} {}", c.brand, c.name));
    format!("{name}, {}, {}: {known}\n", id(device), id(sub))
}
fn cards() -> String {
    let text = |s: &[u16]| {
        let end = s.iter().position(|&c| c == 0).unwrap_or(s.len());
        String::from_utf16_lossy(&s[..end])
    };
    let mut list: Vec<String> = vec![];
    for i in 0.. {
        let mut d: DISPLAY_DEVICEW = unsafe { std::mem::zeroed() };
        d.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
        if unsafe { EnumDisplayDevicesW(std::ptr::null(), i, &mut d, 0) } == 0 {
            break;
        }
        // A card is listed once for each display it can have.
        let line = card(&text(&d.DeviceString), &text(&d.DeviceID));
        if !list.contains(&line) {
            list.push(line);
        }
    }
    list.concat()
}
pub fn text(now: &Snapshot) -> String {
    let bios = |value| hardware::bios(value).unwrap_or_default();
    let windows = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
    let build = hardware::registry(windows, "CurrentBuild").unwrap_or_default();
    let board = hardware::boards()
        .first()
        .map_or(UNKNOWN.into(), |b| format!("{} {}", b.brand, b.name));
    let mut status = String::new();
    for (kind, r) in [
        ("Mouse", &now.mouse),
        ("Headset", &now.headset),
        ("Keyboard", &now.keyboard),
        ("Motherboard lights", &now.board),
        ("Graphics card light", &now.gpu),
    ] {
        status += &format!("{kind}: {}\n", r.status);
    }
    for d in &now.devices {
        status += &format!("{}, {} lights: {}\n", d.name, d.leds, d.status);
    }
    let processes = process_names();
    let brands = hardware::brands();
    let mut apps: Vec<_> = brands
        .iter()
        .flat_map(|b| [maker_app(b, &processes), control_center(b, &processes)])
        .flatten()
        .collect();
    apps.sort();
    apps.dedup();
    let part = |d: &hidapi::DeviceInfo| Part {
        id: (d.vendor_id(), d.product_id()),
        name: d.product_string().unwrap_or_default().trim().into(),
        interface: d.interface_number(),
        page: d.usage_page(),
        usage: d.usage(),
        sizes: caps(d).map_or([0; 3], |c| {
            [
                c.InputReportByteLength,
                c.OutputReportByteLength,
                c.FeatureReportByteLength,
            ]
        }),
    };
    let parts: Vec<_> = HidApi::new().map_or(vec![], |api| {
        for (_, number) in royuan::boards(&api) {
            status += &format!("Keyboard board number: {number}\n");
        }
        let usb = |d: &&hidapi::DeviceInfo| matches!(d.bus_type(), BusType::Usb);
        api.device_list().filter(usb).map(part).collect()
    });
    format!(
        "Peripheral Hub {}, Windows build {build}\n
Motherboard: {} {}: {board}\n
Graphics cards
{}
Memory
{}
Status
{status}
Other lighting apps running: {}\n
USB devices
{}",
        env!("CARGO_PKG_VERSION"),
        bios("BaseBoardManufacturer"),
        bios("BaseBoardProduct"),
        cards(),
        ram::report(),
        if apps.is_empty() {
            "none".into()
        } else {
            apps.join(", ")
        },
        usb(&parts),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn devices_and_cards() {
        let part = |id, name: &str, page| Part {
            id,
            name: name.into(),
            interface: 1,
            page,
            usage: 1,
            sizes: [64, 0, 65],
        };
        let parts = [
            part((0x258A, 0x2023), "Wireless Receiver", 0xFF01),
            part((0x1234, 0xABCD), "Some Keyboard", 0x000C),
            part((0x258A, 0x2023), "Wireless Receiver", 0x0001),
        ];
        assert_eq!(
            usb(&parts),
            "1234:ABCD Some Keyboard: not in the list
  interface 1, page 000C, usage 0001, sizes 64/0/65
258A:2023 Wireless Receiver: Glorious Model D Wireless
  interface 1, page 0001, usage 0001, sizes 64/0/65
  interface 1, page FF01, usage 0001, sizes 64/0/65
"
        );
        assert_eq!(
            card(
                "NVIDIA GeForce RTX 3070",
                r"PCI\VEN_10DE&DEV_2484&SUBSYS_404E1458&REV_A1"
            ),
            "NVIDIA GeForce RTX 3070, 10DE:2484, 1458:404E: Gigabyte RTX 3070 Eagle OC\n"
        );
        assert_eq!(
            card(
                "Intel Graphics",
                r"PCI\VEN_8086&DEV_7D67&SUBSYS_00001458&REV_06"
            ),
            "Intel Graphics, 8086:7D67, 1458:0000: not in the list\n"
        );
    }
    /// Prints this PC's report. Sends nothing to any device.
    #[test]
    #[ignore]
    fn this_pc() {
        println!("{}", text(&Snapshot::default()));
    }
}
