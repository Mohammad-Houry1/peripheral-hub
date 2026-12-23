//! Finding and opening USB devices.
use super::*;

/// Whether this is a supported device, for the hardware list on the Settings page.
pub fn listed(d: &DeviceInfo) -> bool {
    let lists = MICE.iter().chain(HEADSETS.iter()).chain(KEYBOARDS.iter());
    lists.flat_map(|l| &l.usb).any(|id| id.is(d))
        || [0x048d, 0x0db0, 0x1462, 0x26ce].contains(&d.vendor_id())
}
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
/// The program of a device's maker that would fight over it, if one is running.
pub fn maker_app(brand: &str, processes: &[String]) -> Option<&'static str> {
    let (names, app): (&[&str], _) = match brand {
        "Razer" => (&["razer", "synapse"], "Razer software"),
        "Logitech" => (&["lghub"], "Logitech G HUB"),
        "Corsair" => (&["icue", "corsair"], "Corsair iCUE"),
        "SteelSeries" => (&["steelseries"], "SteelSeries GG"),
        "HyperX" => (&["ngenuity"], "HyperX NGENUITY"),
        _ => return None,
    };
    let runs = |p: &String| names.iter().any(|n| p.contains(n));
    processes.iter().any(runs).then_some(app)
}
/// Opens the part of a device that takes its commands: one of these interfaces and usage pages, or
/// for None the one with Razer's 90-byte feature reports.
pub fn open_place(
    api: &HidApi,
    ids: &[hardware::Id],
    places: Option<&[(i32, u16)]>,
) -> Option<HidDevice> {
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
                        page => d.usage_page() == page,
                    }
            })
    };
    let mut list = api
        .device_list()
        .filter(|d| ids.iter().any(|id| id.is(d)) && fits(d));
    list.find_map(|d| d.open_device(api).ok())
}
/// The HID device list, up to date.
pub fn refreshed(api: &mut Option<HidApi>) -> Option<&HidApi> {
    match api {
        Some(a) => a.refresh_devices().ok()?,
        None => *api = Some(HidApi::new().ok()?),
    }
    api.as_ref()
}
