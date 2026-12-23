//! Finding and opening USB devices.
use super::*;

pub fn open_raw(d: &DeviceInfo, access: u32) -> Option<windows_sys::Win32::Foundation::HANDLE> {
    use windows_sys::Win32::{Foundation::INVALID_HANDLE_VALUE, Storage::FileSystem::*};
    let p: Vec<u16> = d
        .path()
        .to_string_lossy()
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let h = unsafe {
        CreateFileW(
            p.as_ptr(),
            access,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        )
    };
    (h != INVALID_HANDLE_VALUE).then_some(h)
}
pub fn caps(
    d: &DeviceInfo,
) -> Option<windows_sys::Win32::Devices::HumanInterfaceDevice::HIDP_CAPS> {
    use windows_sys::Win32::{Devices::HumanInterfaceDevice::*, Foundation::CloseHandle};
    unsafe {
        let h = open_raw(d, 0)?;
        let mut data: PHIDP_PREPARSED_DATA = 0;
        let mut c: HIDP_CAPS = std::mem::zeroed();
        let ok = HidD_GetPreparsedData(h, &mut data) != 0;
        if !ok {
            CloseHandle(h);
            return None;
        }
        let ok = HidP_GetCaps(data, &mut c) == HIDP_STATUS_SUCCESS;
        HidD_FreePreparsedData(data);
        CloseHandle(h);
        ok.then_some(c)
    }
}
/// Fetches an input report, for devices that don't send theirs on their own.
pub fn input_report(dev: &HidDevice, number: u8) -> Option<Vec<u8>> {
    use windows_sys::Win32::{Devices::HumanInterfaceDevice::*, Foundation::CloseHandle};
    let info = dev.get_device_info().ok()?;
    let mut b = vec![0; caps(&info)?.InputReportByteLength as usize];
    *b.first_mut()? = number;
    unsafe {
        let h = open_raw(&info, 0xC000_0000)?; // GENERIC_READ | GENERIC_WRITE
        let done = HidD_GetInputReport(h, b.as_mut_ptr().cast(), b.len() as u32) != 0;
        CloseHandle(h);
        done.then_some(b)
    }
}
pub fn status(present: bool, msg: &str) -> Reading {
    Reading {
        present,
        status: msg.into(),
        ..Default::default()
    }
}
pub fn process_names() -> Vec<String> {
    unsafe {
        let h = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if h == INVALID_HANDLE_VALUE {
            return vec![];
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut v = vec![];
        let mut ok = Process32FirstW(h, &mut entry);
        while ok != 0 {
            let end = entry
                .szExeFile
                .iter()
                .position(|&x| x == 0)
                .unwrap_or(entry.szExeFile.len());
            v.push(String::from_utf16_lossy(&entry.szExeFile[..end]).to_lowercase());
            ok = Process32NextW(h, &mut entry);
        }
        CloseHandle(h);
        v
    }
}
/// The program for all brands that would fight over every light, if one is running.
pub fn rgb_app(processes: &[String]) -> Option<&'static str> {
    let runs = |p: &String| p.contains("openrgb") || p == "signalrgb.exe";
    processes.iter().any(runs).then_some("OpenRGB or SignalRGB")
}
/// The program of a device's maker that would fight over it, if one is running. Those of graphics
/// card makers keep sending colors too.
pub fn maker_app(brand: &str, processes: &[String]) -> Option<&'static str> {
    let (names, app): (&[&str], _) = match brand {
        "Razer" => (&["razer", "synapse"], "Razer software"),
        "Logitech" => (&["lghub"], "Logitech G HUB"),
        "Corsair" => (&["icue"], "Corsair iCUE"),
        "SteelSeries" => (&["steelseries"], "SteelSeries GG"),
        "HyperX" => (&["ngenuity"], "HyperX NGENUITY"),
        "Cooler Master" | "AMD" => (&["masterplus"], "Cooler Master MasterPlus"),
        "Sony" => (&["inzone"], "INZONE Hub"),
        "Audeze" => (&["audeze"], "Audeze's own app"),
        "Roccat" => (&["roccat_swarm", "roccat swarm"], "Roccat Swarm"),
        "Bloody" => (&["bloody"], "Bloody's own app"),
        "NZXT" => (&["nzxt cam"], "NZXT CAM"),
        "Lian Li" => (&["l-connect"], "L-Connect"),
        "Thermaltake" => (&["tt rgb plus", "ttrgbplus"], "TT RGB PLUS"),
        // Memory. Kingston's keeps a service running.
        "Kingston" => (
            &["fury ctrl", "furyctrl", "furycontroller"],
            "Kingston FURY CTRL",
        ),
        "G.Skill" => (&["trident z lighting"], "Trident Z Lighting Control"),
        "XPG" => (&["xpg-prime", "xpg prime"], "XPG PRIME"),
        "Zotac" => (&["firestorm"], "Zotac FireStorm"),
        // Not its server, which keeps running after Precision is closed.
        "EVGA" => (&["precisionx_x", "evgaprecision"], "EVGA Precision X1"),
        "Palit" => (&["thundermaster", "thpanel"], "Palit ThunderMaster"),
        "Gainward" => (&["expertool"], "Gainward EXPERTool"),
        "Colorful" => (&["igamecenter", "igame center"], "Colorful iGame Center"),
        "PNY" => (&["velocityx"], "PNY VelocityX"),
        "GALAX" | "KFA2" => (&["xtreme tuner", "xtremetuner"], "Xtreme Tuner"),
        "Sapphire" => (&["trixx"], "Sapphire TriXX"),
        "PowerColor" => (&["devilzone"], "PowerColor DevilZone"),
        // Behind the driver apps of all keyboards on Royuan boards.
        _ if KEYBOARDS
            .iter()
            .any(|k| k.brand == brand && !k.boards.is_empty()) =>
        {
            (&["iot_driver"], "the keyboard's own driver")
        }
        _ => return None,
    };
    let runs = |p: &String| names.iter().any(|n| p.contains(n));
    processes.iter().any(runs).then_some(app)
}
/// The one that would fight over a motherboard's or graphics card's light, but only while its own
/// lighting page is used. It often runs all the time, so it's no reason to stop.
pub fn control_center(brand: &str, processes: &[String]) -> Option<&'static str> {
    let (names, app): (&[&str], _) = match brand {
        "Gigabyte" => (&["gcc.exe"], "Gigabyte Control Center"),
        "ASUS" => (&["armourycrate.exe"], "Armoury Crate"),
        "MSI" => (&["msi center.exe", "msi.centralserver.exe"], "MSI Center"),
        _ => return None,
    };
    let runs = |p: &String| names.contains(&p.as_str());
    processes.iter().any(runs).then_some(app)
}
/// Which plug a HID path is of: the same for all parts of one interface, different for two of the
/// same device.
pub fn unit(path: &str) -> String {
    // \\?\hid#vid_1b1c&pid_1b2e&mi_01&col02#8&2f3a1c0b&0&0001#{...}: the last number is the part's.
    let plug = path.split('#').nth(2).unwrap_or(path);
    plug.rsplit_once('&').map_or(plug, |(unit, _)| unit).into()
}
/// Opens each one of the same device, one part per unit. Of each product (a cable and a receiver are
/// two) it's the first kind of part that opens, or the kind of those in `have`, which are open already.
fn each_unit<K: PartialEq, T>(
    list: &[((u16, K), String)],
    have: &[String],
    open: impl Fn(usize) -> Option<T>,
) -> Vec<(String, T)> {
    let mut kinds: Vec<&(u16, K)> = vec![];
    for (kind, unit) in list {
        if have.contains(unit) && !kinds.iter().any(|k| k.0 == kind.0) {
            kinds.push(kind);
        }
    }
    let mut found: Vec<(String, T)> = vec![];
    for (i, (kind, unit)) in list.iter().enumerate() {
        let known = have.contains(unit) || found.iter().any(|(u, _)| u == unit);
        let chosen = kinds.iter().find(|k| k.0 == kind.0);
        if known || chosen.is_some_and(|k| *k != kind) {
            continue;
        }
        if let Some(opened) = open(i) {
            if chosen.is_none() {
                kinds.push(kind);
            }
            found.push((unit.clone(), opened));
        }
    }
    found
}
/// Opens the part of a device that takes its commands: one of these interfaces and usage pages, or
/// for None the one with Razer's 90-byte feature reports. Once for each such device that is plugged
/// in, with its `unit`, except those in `have`.
pub fn open_units(
    api: &HidApi,
    ids: &[hardware::Id],
    places: Option<&[(i32, u16)]>,
    have: &[String],
) -> Vec<(String, HidDevice)> {
    let fits = |d: &DeviceInfo| {
        let Some(c) = caps(d) else { return false };
        let Some(places) = places else {
            return c.FeatureReportByteLength == 91;
        };
        let takes = c.OutputReportByteLength > 0 || c.FeatureReportByteLength > 0;
        takes
            && places.iter().any(|&(interface, page)| {
                [-1, d.interface_number()].contains(&interface)
                    && match page {
                        ANY => d.usage_page() >= 0xff00,
                        OWN => d.usage_page() >= 0x100,
                        page => d.usage_page() == page,
                    }
            })
    };
    let list: Vec<_> = api
        .device_list()
        .filter(|d| ids.iter().any(|id| id.is(d)) && fits(d))
        .collect();
    let kind = |d: &DeviceInfo| (d.product_id(), (d.interface_number(), d.usage_page()));
    let units: Vec<_> = list
        .iter()
        .map(|d| (kind(d), unit(&d.path().to_string_lossy())))
        .collect();
    each_unit(&units, have, |i| list[i].open_device(api).ok())
}
/// The same for a single one of them.
pub fn open_place(
    api: &HidApi,
    ids: &[hardware::Id],
    places: Option<&[(i32, u16)]>,
) -> Option<HidDevice> {
    Some(open_units(api, ids, places, &[]).into_iter().next()?.1)
}
/// The HID device list, up to date.
pub fn refreshed(api: &mut Option<HidApi>) -> Option<&HidApi> {
    match api {
        Some(a) => a.refresh_devices().ok()?,
        None => *api = Some(HidApi::new().ok()?),
    }
    api.as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn units_of_the_same_device() {
        let path = |unit, part| {
            format!(r"\\?\hid#vid_1b1c&pid_1b2e&mi_01&col0{part}#8&{unit}&0&000{part}#{{4d1e55b2}}")
        };
        assert_eq!(unit(&path("2f3a", 1)), unit(&path("2f3a", 2)));
        assert_ne!(unit(&path("2f3a", 1)), unit(&path("99bc", 1)));
        // Two mice, the first of which has a part that doesn't open, and a part of another kind.
        let part = |place, unit: &str| ((0, place), unit.to_string());
        let list = [
            part(1, "a"),
            part(1, "a"),
            part(2, "a"),
            part(1, "b"),
            part(1, "b"),
        ];
        let open = |i| (i != 0).then_some(i);
        let names = |have: &[&str]| {
            let have: Vec<_> = have.iter().map(|h| h.to_string()).collect();
            each_unit(&list, &have, open)
        };
        assert_eq!(names(&[]), [("a".into(), 1), ("b".into(), 3)]);
        assert_eq!(names(&["b"]), [("a".into(), 1)]);
        assert!(names(&["a", "b"]).is_empty());
        // A cable plugged in next to the receiver is another product, and has to be lit too.
        let part = |product, place, unit: &str| ((product, place), unit.to_string());
        let list = [
            part(1, 0, "cable"),
            part(1, 1, "cable"),
            part(2, 0, "receiver"),
        ];
        let names = |have: &[String]| each_unit(&list, have, Some);
        assert_eq!(names(&[]), [("cable".into(), 0), ("receiver".into(), 2)]);
        assert_eq!(names(&["receiver".into()]), [("cable".into(), 0)]);
    }
    #[test]
    fn apps_of_card_and_board_makers() {
        let runs = |p: &str| vec!["explorer.exe".to_string(), p.to_string()];
        assert_eq!(
            maker_app("Zotac", &runs("firestorm.exe")),
            Some("Zotac FireStorm")
        );
        assert_eq!(maker_app("Gigabyte", &runs("firestorm.exe")), None);
        // Its helper keeps running after Precision is closed.
        assert_eq!(maker_app("EVGA", &runs("precisionxserver.exe")), None);
        assert_eq!(
            maker_app("EVGA", &runs("precisionx_x64.exe")),
            Some("EVGA Precision X1")
        );
        // Its service runs without iCUE too.
        let service = runs("corsairdevicecontrolservice.exe");
        assert_eq!(maker_app("Corsair", &service), None);
        let gcc = Some("Gigabyte Control Center");
        assert_eq!(control_center("Gigabyte", &runs("gcc.exe")), gcc);
        assert_eq!(control_center("Gigabyte", &runs("armourycrate.exe")), None);
        assert_eq!(
            control_center("ASUS", &runs("armourycrate.exe")),
            Some("Armoury Crate")
        );
    }
}
