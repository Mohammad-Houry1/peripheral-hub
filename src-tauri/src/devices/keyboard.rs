//! HyperX Alloy keyboards: live lighting and saving to the keyboard.
use super::*;

pub fn keyboard_collection(d: &DeviceInfo) -> bool {
    KEYBOARDS.iter().any(|k| k.full && k.usb[0].is(d))
        && d.interface_number() == 2
        && d.usage_page() == 0xff13
}
/// HyperX FF13 collection. On the owner's 03F0:098F the interrupt OUT pipe never drains
/// (WriteFile times out), while HidD_SetOutputReport over the control pipe is accepted.
pub struct Kb(windows_sys::Win32::Foundation::HANDLE);
impl Kb {
    pub fn open(api: &HidApi) -> Option<Self> {
        let list: Vec<_> = api
            .device_list()
            .filter(|d| {
                keyboard_collection(d) && caps(d).is_some_and(|c| c.OutputReportByteLength == 65)
            })
            .collect();
        let [d] = list[..] else { return None };
        open_raw(d, 0xC000_0000).map(Kb) // GENERIC_READ | GENERIC_WRITE
    }
}
impl Drop for Kb {
    fn drop(&mut self) {
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0) };
    }
}
/// Frames for an onboard profile: one for steady effects, otherwise one cycle in 56 frames,
/// the count NGENUITY saved for Breathing. Key-press effects need the app, so none.
pub fn saved_frames(c: &Config) -> Option<Vec<[[u8; 3]; 94]>> {
    if reactive(&c.kb_effect) {
        return None;
    }
    // The saved profile outlives "All lights off", so it keeps its colors.
    let c = &Config {
        lights_off: false,
        ..c.clone()
    };
    let n = if animated(&c.kb_effect) { 56 } else { 1 };
    let none = [f64::NEG_INFINITY; 94];
    Some(
        (0..n)
            .map(|i| keyboard_colors(c, cycle(c) * i as f64 / n as f64, &none))
            .collect(),
    )
}
/// Saves the current lighting to onboard profile 1-3 with NGENUITY's command sequence.
/// The profile's key table is read first and written back unchanged, and every command
/// must be acknowledged before the next one is sent.
pub fn keyboard_save(
    api: &HidApi,
    c: &Config,
    profile: u8,
    game: [u8; 5],
) -> Result<String, String> {
    if process_names()
        .iter()
        .any(|p| p.contains("ngenuity") || p.contains("openrgb"))
    {
        return Err("Close NGENUITY and OpenRGB before saving to the keyboard.".into());
    }
    let Some(frames) = saved_frames(c) else {
        return Err(
            "Key-press effects run in the app, so they can't be saved to the keyboard.".into(),
        );
    };
    let list: Vec<_> = api
        .device_list()
        .filter(|d| {
            keyboard_collection(d)
                && caps(d).is_some_and(|x| {
                    x.OutputReportByteLength == 65 && x.InputReportByteLength == 65
                })
        })
        .collect();
    let [d] = list[..] else {
        return Err("Keyboard lighting interface not found.".into());
    };
    let Ok(dev) = d.open_device(api) else {
        return Err("Couldn't open the keyboard.".into());
    };
    let ask = |r: &[u8; 65]| -> Option<[u8; 64]> {
        dev.send_output_report(r).ok()?;
        if r[1] == 0xa4 {
            return Some([0; 64]);
        }
        let mut b = [0u8; 64];
        // Skip replies to anything else still queued; give up after a second of silence.
        for _ in 0..40 {
            match dev.read_timeout(&mut b, 1000) {
                Ok(n) if hyperx_ack(r, &b[..n]) => return Some(b),
                Ok(n) if n > 0 => continue,
                _ => return None,
            }
        }
        None
    };
    let mut table = [[0u8; 60]; 13];
    for (i, chunk) in table.iter_mut().enumerate() {
        let Some(b) = ask(&hyperx_table_read(profile, i as u8 + 1)) else {
            return Err("The keyboard didn't answer, so nothing was written.".into());
        };
        chunk.copy_from_slice(&b[4..64]);
    }
    let Some(reports) = hyperx_save(profile, &frames, game, &table) else {
        return Err("Unsupported keyboard profile.".into());
    };
    for (i, r) in reports.iter().enumerate() {
        if ask(r).is_none() {
            return Err(format!(
                "The keyboard stopped answering at step {} of {}. Save again before relying on profile {profile}.",
                i + 1,
                reports.len()
            ));
        }
    }
    Ok(format!("Saved to keyboard profile {profile}."))
}
/// Records the time t for every key that is down now or was pressed since the last poll.
/// Only used for the key-press effects; key state is never stored or logged.
pub fn poll_keys(pressed: &mut [f64; 94], t: f64) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    for (v, _, _, vk) in HYPERX_KEYS {
        if vk != 0 && unsafe { GetAsyncKeyState(vk as i32) } as u16 & 0x8001 != 0 {
            pressed[v as usize] = t
        }
    }
}
pub fn keyboard_send(dev: &Kb, frame: &[[u8; 3]; 94]) -> bool {
    hyperx_frames(frame).iter().all(|f| unsafe {
        windows_sys::Win32::Devices::HumanInterfaceDevice::HidD_SetOutputReport(
            dev.0,
            f.as_ptr().cast(),
            f.len() as u32,
        ) != 0
    })
}
/// How often an unchanged keyboard frame is resent so the keyboard keeps showing it.
pub const KEEPALIVE_MS: u64 = 500;
