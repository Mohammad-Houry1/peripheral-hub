use crate::{gpu::Light, model::*, protocol::*};
use hidapi::{DeviceInfo, HidApi, HidDevice};
use std::{
    fs,
    path::PathBuf,
    sync::mpsc::{Receiver, Sender},
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
    System::Diagnostics::ToolHelp::*,
};
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Snapshot {
    pub mouse: Reading,
    pub headset: Reading,
    pub keyboard: Reading,
    /// The motherboard's lighting chip.
    pub board: Reading,
    /// The graphics card's light.
    pub gpu: Reading,
    pub message: String,
    pub mouse_est: Option<f64>,
    pub headset_est: Option<f64>,
}
pub enum Command {
    Settings(Config),
    MouseWrite(MouseAction),
    /// Onboard profile 1-3 and the game mode bytes for it.
    KeyboardSave(u8, [u8; 5]),
    /// Idle minutes before the headset powers off, 0 for never.
    HeadsetStandby(u8),
    Refresh,
    Exit,
}
pub enum Event {
    Snapshot(Snapshot),
    /// Something the app noticed on its own: battery, cable, connection.
    /// The kind picks the icon; then title and message.
    Alert(&'static str, String, String),
    /// How a command the user sent turned out.
    Reply(&'static str, Result<String, String>),
}
fn reply(
    tx: &Sender<Event>,
    s: &mut Snapshot,
    title: &'static str,
    result: Result<String, String>,
) {
    s.message = result.clone().unwrap_or_else(|e| e);
    let _ = tx.send(Event::Reply(title, result));
}
fn exact(d: &DeviceInfo, vid: u16, pid: u16) -> bool {
    d.vendor_id() == vid && d.product_id() == pid
}
fn mouse_collection(d: &DeviceInfo) -> bool {
    exact(d, 0x258a, d.product_id())
        && [0x2012, 0x2023].contains(&d.product_id())
        && d.interface_number() == 2
        && [0xff00, 0xff01, 0xffff].contains(&d.usage_page())
}
fn headset_collection(d: &DeviceInfo) -> bool {
    exact(d, 0x1532, 0x0552)
        && d.interface_number() == 3
        && d.usage_page() == 0xff00
        && [0, 1].contains(&d.usage())
}
fn keyboard_collection(d: &DeviceInfo) -> bool {
    exact(d, 0x03f0, 0x098f) && d.interface_number() == 2 && d.usage_page() == 0xff13
}
fn open_raw(d: &DeviceInfo, access: u32) -> Option<windows_sys::Win32::Foundation::HANDLE> {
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
/// HyperX FF13 collection. On the owner's 03F0:098F the interrupt OUT pipe never drains
/// (WriteFile times out), while HidD_SetOutputReport over the control pipe is accepted.
struct Kb(windows_sys::Win32::Foundation::HANDLE);
impl Drop for Kb {
    fn drop(&mut self) {
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0) };
    }
}
fn caps(d: &DeviceInfo) -> Option<windows_sys::Win32::Devices::HumanInterfaceDevice::HIDP_CAPS> {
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
fn mouse_write(api: &HidApi, action: &MouseAction) -> Result<String, String> {
    if process_names()
        .iter()
        .any(|p| p.contains("glorious") || p == "core.exe" || p.contains("openrgb"))
    {
        return Err("Close Glorious CORE and OpenRGB before writing settings.".into());
    }
    let Some(reports) = action.reports() else {
        return Err("Unsupported mouse setting.".into());
    };
    for pid in [0x2012, 0x2023] {
        let list: Vec<_> = api
            .device_list()
            .filter(|d| {
                mouse_collection(d)
                    && d.product_id() == pid
                    && caps(d).is_some_and(|c| c.FeatureReportByteLength == 65)
            })
            .collect();
        if list.len() != 1 {
            continue;
        }
        let Ok(dev) = list[0].open_device(api) else {
            continue;
        };
        // Require a successful harmless query on the same report channel before a write.
        let mut response = [0u8; 65];
        if dev.send_feature_report(&mouse_request()).is_err() {
            continue;
        }
        thread::sleep(Duration::from_millis(65));
        let verified = dev
            .get_feature_report(&mut response)
            .ok()
            .and_then(|n| mouse_reply(&response[..n.min(65)]))
            .is_some();
        if !verified {
            continue;
        }
        for report in reports {
            if let Err(e) = dev.send_feature_report(&report) {
                return Err(format!("Mouse setting transfer failed: {e}"));
            }
            thread::sleep(Duration::from_millis(80));
        }
        return Ok("Mouse setting sent; device acceptance cannot be read back. Verify physically or in CORE.".into());
    }
    Err(
        "No matching awake Model D with a validated battery response. Connect the USB cable and retry."
            .into(),
    )
}
fn status(present: bool, msg: &str) -> Reading {
    Reading {
        present,
        status: msg.into(),
        ..Default::default()
    }
}
fn mouse_read(api: &HidApi, conflict: bool) -> Reading {
    let present = api
        .device_list()
        .any(|d| d.vendor_id() == 0x258a && [0x2012, 0x2023].contains(&d.product_id()));
    if !present {
        return status(false, "USB interface not detected");
    }
    if conflict {
        return Reading {
            paused: Some("Glorious CORE"),
            ..status(true, "Glorious CORE running — query paused")
        };
    }
    for pid in [0x2012, 0x2023] {
        for d in api.device_list().filter(|d| {
            mouse_collection(d)
                && d.product_id() == pid
                && caps(d).is_some_and(|c| c.FeatureReportByteLength == 65)
        }) {
            let Ok(dev) = d.open_device(api) else {
                continue;
            };
            let q = mouse_request();
            if dev.send_feature_report(&q).is_err() {
                continue;
            }
            thread::sleep(Duration::from_millis(65));
            let mut b = [0u8; 65];
            if let Ok(n) = dev.get_feature_report(&mut b) {
                if let Some((p, c)) = mouse_reply(&b[..n.min(65)]) {
                    return Reading {
                        present: true,
                        percent: Some(p),
                        cable: Some(c),
                        status: if pid == 0x2012 {
                            "Wired response"
                        } else {
                            "Wireless response"
                        }
                        .into(),
                        updated: now(),
                        paused: None,
                    };
                }
            }
        }
    }
    status(true, "USB present • battery unavailable / sleeping")
}
fn process_names() -> Vec<String> {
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
struct Headset {
    dev: HidDevice,
    frames: Stream,
    seq: u8,
    reading: Reading,
}
impl Headset {
    fn open(api: &HidApi) -> Option<Self> {
        let candidates: Vec<_> = api
            .device_list()
            .filter(|d| {
                headset_collection(d)
                    && caps(d).is_some_and(|c| {
                        c.InputReportByteLength == 64 && c.OutputReportByteLength == 64
                    })
            })
            .collect();
        if candidates.len() != 1 {
            return None;
        }
        let dev = candidates[0].open_device(api).ok()?;
        Some(Self {
            dev,
            frames: Stream::default(),
            seq: 0,
            reading: status(true, "Receiver present • waiting for telemetry"),
        })
    }
    fn consider(&mut self, f: &[u8]) {
        if let Some(on) = link(f) {
            if !on {
                self.reading = status(true, "Receiver present • headset link down")
            } else {
                self.reading.status = "Wireless link reported online".into()
            }
        }
        if let Some(p) = telemetry(f, 0x21, 2).filter(|&p| p <= 100) {
            self.reading.percent = Some(p);
            self.reading.updated = now();
            self.reading.status = "Passive battery report".into()
        }
        if let Some(b) = telemetry(f, 0x2a, 2).filter(|&b| b <= 1) {
            self.reading.cable = Some(b == 1);
        }
    }
    fn read(&mut self, ms: i32) -> Result<Vec<Vec<u8>>, ()> {
        let mut b = [0; 64];
        let n = self.dev.read_timeout(&mut b, ms).map_err(|_| ())?;
        Ok(self.frames.feed(&b[..n]))
    }
    fn passive(&mut self) -> bool {
        for _ in 0..4 {
            match self.read(0) {
                Ok(frames) => {
                    if frames.is_empty() {
                        break;
                    }
                    for f in frames {
                        self.consider(&f);
                    }
                }
                Err(_) => return false,
            }
        }
        true
    }
    fn exchange(
        &mut self,
        group: u8,
        body: &[u8],
        ms: u64,
        accept: impl Fn(&[u8], u8) -> bool,
    ) -> Option<Vec<u8>> {
        self.seq = self.seq % 127 + 1;
        let seq = self.seq;
        let p = razer_frame(seq, group, body);
        self.dev.write(&p).ok()?; // byte count is 0 on synchronous completion; see keyboard_send
        let deadline = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < deadline {
            let left = deadline
                .saturating_duration_since(Instant::now())
                .as_millis()
                .min(100) as i32;
            let frames = self.read(left.max(1)).ok()?;
            for f in frames {
                self.consider(&f);
                if accept(&f, seq) {
                    return Some(f);
                }
            }
        }
        None
    }
    fn route(&mut self, on: bool) -> bool {
        self.exchange(0x0e, &[2, 0xe1, on as u8], 800, |f, s| {
            f.len() >= 13 && f[10] == 0x0e && f[11] == (0x80 | s) && f[12] == 0
        })
        .is_some()
    }
    /// Runs `f` with commands routed to the headset. Requires a handshake, a reported online
    /// link and the local route first, and always attempts to restore the route.
    fn routed<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> Result<T, &'static str> {
        const NO_REPLY: &str = "The receiver didn't answer. Nothing was changed.";
        let mut handshake = [0u8; 64];
        handshake[..2].copy_from_slice(&[1, 0x40]);
        if self.dev.write(&handshake).is_err() {
            return Err(NO_REPLY);
        }
        let mut reply = [0u8; 64];
        let end = Instant::now() + Duration::from_millis(500);
        let mut ok = false;
        while Instant::now() < end {
            match self.dev.read_timeout(&mut reply, 80) {
                Ok(n) if n >= 4 && reply[..4] == [1, 0x40, 1, 1] => {
                    ok = true;
                    break;
                }
                Ok(n) => {
                    for f in self.frames.feed(&reply[..n]) {
                        self.consider(&f)
                    }
                }
                Err(_) => return Err(NO_REPLY),
            }
        }
        if !ok {
            return Err(NO_REPLY);
        }
        let online = self
            .exchange(0x0e, &[1, 0xe3], 900, |f, _| {
                f.len() == 12 && f[10] == 0xe3 && f[11] <= 1
            })
            .and_then(|f| link(&f));
        if online != Some(true) {
            return Err("The headset is off or out of range. Turn it on and try again.");
        }
        let local = self
            .exchange(0x0e, &[1, 0xe0], 900, |f, _| {
                f.len() == 12 && f[10] == 0xe0 && f[11] <= 1
            })
            .map(|f| f[11] == 0);
        if local != Some(true) {
            return Err(NO_REPLY);
        }
        let out = self.route(true).then(|| f(self));
        if !self.route(false) {
            self.reading.status = "Route restore not confirmed • disable active queries".into();
            return Err("The receiver didn't confirm its normal mode. If audio stops, replug it.");
        }
        out.ok_or(NO_REPLY)
    }
    /// One family-8 command; returns the single value byte of its reply.
    fn ask(&mut self, body: &[u8], ms: u64) -> Option<u8> {
        let selector = body[1];
        self.exchange(8, body, ms, |f, _| telemetry(f, selector, 1).is_some())
            .and_then(|f| telemetry(&f, selector, 1))
    }
    fn standby(&mut self, min: u8) -> Result<String, String> {
        let Some(set) = standby_set(min) else {
            return Err("Unsupported headset setting.".into());
        };
        match self.routed(|h| {
            h.ask(&set, 1200);
            h.ask(&[3, 0x2c, 0, 0], 1200)
        }) {
            Ok(Some(v)) if v == min && min == 0 => Ok("Auto power-off is now off.".into()),
            Ok(Some(v)) if v == min => Ok(format!("Turns off after {min} idle minutes.")),
            Ok(Some(v)) => Err(format!("The headset kept its old setting: {v} minutes.")),
            Ok(None) => Err("Sent, but the headset didn't confirm it.".into()),
            Err(e) => Err(e.into()),
        }
    }
    fn query(&mut self) {
        let Ok((Some(p), c)) = self.routed(|h| {
            let p = h.ask(&[3, 0x21, 0, 0], 1200).filter(|&p| p <= 100);
            let c = p
                .and_then(|_| h.ask(&[3, 0x2a, 0, 0], 1000))
                .filter(|&x| x <= 1)
                .map(|x| x == 1);
            (p, c)
        }) else {
            return;
        };
        self.reading = Reading {
            present: true,
            percent: Some(p),
            cable: c,
            status: "Active battery response (experimental)".into(),
            updated: now(),
            paused: None,
        };
    }
}
/// Records a reading when it changed, and every 10 minutes while it stays the same.
fn append(samples: &mut Vec<Sample>, id: &str, r: &Reading) {
    let Some(p) = r.percent else { return };
    if r.updated == 0 {
        return;
    }
    if samples
        .iter()
        .rev()
        .find(|s| s.device == id)
        .is_some_and(|s| {
            let wait = if s.percent == p && s.cable == r.cable {
                600
            } else {
                60
            };
            s.time + wait > r.updated
        })
    {
        return;
    }
    samples.push(Sample {
        time: r.updated,
        device: id.into(),
        percent: p,
        cable: r.cable,
    });
    if samples.len() > 10080 {
        samples.drain(..samples.len() - 10080);
    }
}
fn persist_history(path: &PathBuf, samples: &[Sample]) {
    if let Ok(s) = serde_json::to_vec(samples) {
        let _ = write_atomic(path, &s);
    }
    let mut csv = String::from("unix_seconds,device,battery_percent,cable_connected\r\n");
    for s in samples {
        csv.push_str(&format!(
            "{},{},{},{}\r\n",
            s.time,
            s.device,
            s.percent,
            s.cable.map(|x| x.to_string()).unwrap_or_default()
        ));
    }
    let _ = fs::write(path.with_extension("csv"), csv);
}
fn scale(c: [u8; 3], k: f64) -> [u8; 3] {
    c.map(|x| (x as f64 * k.clamp(0.0, 1.0)) as u8)
}
/// Fully saturated color at hue h (in turns; any real number).
fn hue(h: f64) -> [u8; 3] {
    let h = h.rem_euclid(1.0) * 6.0;
    let x = 1.0 - (h % 2.0 - 1.0).abs();
    let (r, g, b) = match h as u8 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    [r, g, b].map(|v: f64| (v * 255.0) as u8)
}
fn mix(a: [u8; 3], b: [u8; 3], k: f64) -> [u8; 3] {
    let k = k.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| (a[i] as f64 + (b[i] as f64 - a[i] as f64) * k) as u8)
}
fn brighter(a: [u8; 3], b: [u8; 3]) -> [u8; 3] {
    [0, 1, 2].map(|i| a[i].max(b[i]))
}
/// splitmix64: deterministic noise, so Confetti needs no stored random state.
fn noise(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}
const SUN: [[u8; 3]; 2] = [[255, 40, 0], [255, 190, 0]];
const TWILIGHT: [[u8; 3]; 2] = [[110, 0, 255], [0, 140, 255]];
const FLAME: [[u8; 3]; 3] = [[255, 220, 90], [255, 110, 0], [180, 0, 0]];
/// Effects that light keys as they're pressed. Only these read which keys are down.
fn reactive(effect: &str) -> bool {
    matches!(effect, "fade" | "explosion" | "flame")
}
/// Effects whose frames change over time. The others only need a keepalive resend.
fn animated(effect: &str) -> bool {
    !matches!(effect, "static" | "perkey")
}
/// Seconds per cycle of the keyboard effect: `slow` at 0% speed, `quick` at 100%.
/// For the key-press effects it is how long a lit key takes to fade.
fn cycle(c: &Config) -> f64 {
    let (slow, quick) = match c.kb_effect.as_str() {
        "breathing" => (8.0, 1.5),
        "spectrum" => (20.0, 3.0),
        "wave" => (6.0, 1.5),
        "sun" | "twilight" => (10.0, 2.0),
        "swipe" => (4.0, 0.8),
        "confetti" => (1.6, 0.4),
        _ => (2.0, 0.4),
    };
    slow - (slow - quick) * c.kb_speed as f64 / 100.0
}
/// Frames for an onboard profile: one for steady effects, otherwise one cycle in 56 frames,
/// the count NGENUITY saved for Breathing. Key-press effects need the app, so none.
fn saved_frames(c: &Config) -> Option<Vec<[[u8; 3]; 94]>> {
    if reactive(&c.kb_effect) {
        return None;
    }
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
fn keyboard_save(api: &HidApi, c: &Config, profile: u8, game: [u8; 5]) -> Result<String, String> {
    if process_names()
        .iter()
        .any(|p| p.contains("ngenuity") || p.contains("openrgb"))
    {
        return Err("Close NGENUITY and OpenRGB before saving to the keyboard.".into());
    }
    let Some(frames) = saved_frames(c) else {
        return Err("Key-press effects run in the app, so they can't be saved to the keyboard.".into());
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
/// One frame of keyboard lighting, indexed by LED value, t seconds into the effect.
/// `pressed` holds when each LED's key was last seen down (reactive effects only).
fn keyboard_colors(c: &Config, t: f64, pressed: &[f64; 94]) -> [[u8; 3]; 94] {
    use std::f64::consts::TAU;
    let base = rgb(&c.color).unwrap_or([139, 92, 246]);
    let p = cycle(c);
    let mut out = [base; 94];
    match c.kb_effect.as_str() {
        "perkey" => {
            for (k, v) in &c.keys {
                if let Some(x) = rgb(v) {
                    out[*k as usize] = x
                }
            }
        }
        "breathing" => out = [scale(base, 0.5 - 0.5 * (t * TAU / p).cos()); 94],
        "spectrum" => out = [hue(t / p); 94],
        "wave" => {
            for (v, x, _, _) in HYPERX_KEYS {
                out[v as usize] = hue(t / p - x as f64 / 73.0)
            }
        }
        "sun" | "twilight" => {
            let [a, b] = if c.kb_effect == "sun" { SUN } else { TWILIGHT };
            for (v, x, r, _) in HYPERX_KEYS {
                let at = t / p - x as f64 / 73.0 - r as f64 / 12.0;
                out[v as usize] = mix(a, b, 0.5 + 0.5 * (TAU * at).sin())
            }
        }
        "swipe" => {
            // A band of the main color crosses the keyboard, then the next pass starts.
            let p = (t / p).fract() * 93.0 - 10.0;
            for (v, x, _, _) in HYPERX_KEYS {
                out[v as usize] = scale(base, 1.0 - (x as f64 - p).abs() / 10.0)
            }
        }
        "confetti" => {
            // Each key gets its own timeslots; about one slot in five flashes a random color.
            let slot = p;
            for (v, _, _, _) in HYPERX_KEYS {
                let at = t / slot + (noise(v as u64) % 1000) as f64 / 1000.0;
                let h = noise(((v as u64) << 32) ^ at.floor() as u64);
                out[v as usize] = if h % 5 == 0 {
                    scale(hue((h >> 8) as f64 / 4096.0), 1.0 - at.fract())
                } else {
                    [0; 3]
                }
            }
        }
        "fade" | "explosion" | "flame" => {
            let life = p;
            out = [[0; 3]; 94];
            for (v, x, r, _) in HYPERX_KEYS {
                let age = t - pressed[v as usize];
                if !(0.0..life).contains(&age) {
                    continue;
                }
                let f = age / life;
                match c.kb_effect.as_str() {
                    "fade" => out[v as usize] = brighter(out[v as usize], scale(base, 1.0 - f)),
                    "flame" => {
                        // Flares yellow, then burns down through orange to red.
                        let fire = if f < 0.3 {
                            mix(FLAME[0], FLAME[1], f / 0.3)
                        } else {
                            mix(FLAME[1], FLAME[2], (f - 0.3) / 0.7)
                        };
                        out[v as usize] = brighter(out[v as usize], scale(fire, 1.0 - f * f))
                    }
                    _ => {
                        // A ring of the main color spreads out from the key (rows are 4 units apart).
                        for (w, x2, r2, _) in HYPERX_KEYS {
                            let d = (x2 as f64 - x as f64).hypot((r2 as f64 - r as f64) * 4.0);
                            let k = (1.0 - (d - f * 40.0).abs() / 5.0) * (1.0 - f);
                            out[w as usize] = brighter(out[w as usize], scale(base, k))
                        }
                    }
                }
            }
        }
        _ => {}
    }
    let level = if c.rgb_enabled {
        c.brightness as f64 / 100.0
    } else {
        0.0
    };
    out.map(|x| scale(x, level))
}
/// Records the time t for every key that is down now or was pressed since the last poll.
/// Only used for the key-press effects; key state is never stored or logged.
fn poll_keys(pressed: &mut [f64; 94], t: f64) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    for (v, _, _, vk) in HYPERX_KEYS {
        if vk != 0 && unsafe { GetAsyncKeyState(vk as i32) } as u16 & 0x8001 != 0 {
            pressed[v as usize] = t
        }
    }
}
/// The mouse's closest onboard match for the keyboard lighting. Per-key and the key-press
/// effects become Solid in the main color.
fn mouse_sync_action(c: &Config) -> MouseAction {
    let color = rgb(&c.color).unwrap_or([139, 92, 246]);
    let (effect, colors) = match c.kb_effect.as_str() {
        _ if !c.rgb_enabled || c.brightness == 0 => (0, vec![]),
        "breathing" => (5, vec![color]),
        "spectrum" | "confetti" => (2, vec![]),
        "wave" => (1, vec![]),
        "swipe" => (6, vec![]),
        "sun" => (3, SUN.to_vec()),
        "twilight" => (3, TWILIGHT.to_vec()),
        "flame" => (7, vec![FLAME[1], FLAME[2]]),
        _ => (4, vec![color]),
    };
    MouseAction::Lighting {
        effect,
        colors,
        rate: c.kb_speed,
        brightness: c.brightness,
        wireless: None,
    }
}
/// The color a motherboard zone or the graphics card shows t seconds in, on the same clock as the
/// keyboard. A synced one shows the keyboard effect's closest match in a single color.
fn zone_color(c: &Config, z: &Zone, t: f64) -> [u8; 3] {
    let mut look = if z.sync {
        Config {
            keys: Default::default(),
            ..c.clone()
        }
    } else {
        Config {
            kb_effect: z.effect.clone(),
            color: z.color.clone(),
            brightness: z.brightness,
            kb_speed: z.speed,
            rgb_enabled: z.effect != "off",
            ..Default::default()
        }
    };
    look.kb_effect = zone_effect(&look.kb_effect).into();
    keyboard_colors(&look, t, &[f64::NEG_INFINITY; 94])[0]
}
fn zone_colors(c: &Config, t: f64) -> [[u8; 3]; 6] {
    let mut out = [[0; 3]; 6];
    for (z, color) in c.zones.iter().zip(&mut out) {
        *color = zone_color(c, z, t);
    }
    out
}
fn zone_effect(effect: &str) -> &str {
    match effect {
        "confetti" => "spectrum",
        "swipe" => "breathing",
        "breathing" | "spectrum" | "wave" | "sun" | "twilight" => effect,
        _ => "static",
    }
}
/// Whether a zone needs a new color 20 times a second.
fn zone_moves(c: &Config, z: &Zone) -> bool {
    animated(zone_effect(if z.sync { &c.kb_effect } else { &z.effect }))
}
/// Gigabyte's motherboard lighting chip, open for writing.
struct Board {
    dev: HidDevice,
    /// Colors last sent, and when all of them were last sent together.
    shown: Option<([[u8; 3]; 6], Instant)>,
}
impl Board {
    fn open(api: &HidApi) -> Option<Self> {
        let d = api.device_list().find(|d| {
            exact(d, 0x048d, 0x5711)
                && (d.usage_page(), d.usage()) == (0xff89, 0xcc)
                && caps(d).is_some_and(|c| c.FeatureReportByteLength == 64)
        })?;
        let dev = d.open_device(api).ok()?;
        // Only write to a chip that says what it is.
        dev.send_feature_report(&board_command(&[0x60])).ok()?;
        let mut b = [0u8; 64];
        b[0] = 0xcc;
        dev.get_feature_report(&mut b).ok()?;
        b[12..]
            .starts_with(b"IT5711-GIGABYTE")
            .then_some(Self { dev, shown: None })
    }
    fn send(&self, reports: &[[u8; 64]]) -> bool {
        reports
            .iter()
            .all(|r| self.dev.send_feature_report(r).is_ok())
    }
    /// Sends the zones that changed, and all of them every 5 seconds in case another app or
    /// the chip itself replaced them.
    fn show(&mut self, colors: [[u8; 3]; 6]) -> bool {
        // First use, or the PC slept and the chip may have reset.
        if self
            .shown
            .as_ref()
            .map_or(true, |(_, at)| at.elapsed() > Duration::from_secs(20))
        {
            self.shown = None;
            if !self.send(&board_setup()) {
                return false;
            }
            thread::sleep(Duration::from_millis(50));
        }
        let last = self
            .shown
            .filter(|(_, at)| at.elapsed() < Duration::from_secs(5));
        let mut reports: Vec<_> = (0..6)
            .filter(|&i| last.map_or(true, |(old, _)| old[i] != colors[i]))
            .map(|i| board_zone(BOARD_ZONES[i], colors[i]))
            .collect();
        if !reports.is_empty() {
            reports.push(board_commit());
        }
        self.shown = Some((colors, last.map_or_else(Instant::now, |(_, at)| at)));
        self.send(&reports)
    }
}
fn keyboard_send(dev: &Kb, frame: &[[u8; 3]; 94]) -> bool {
    hyperx_frames(frame).iter().all(|f| unsafe {
        windows_sys::Win32::Devices::HumanInterfaceDevice::HidD_SetOutputReport(
            dev.0,
            f.as_ptr().cast(),
            f.len() as u32,
        ) != 0
    })
}
/// How often an unchanged keyboard frame is resent so the keyboard keeps showing it.
const KEEPALIVE_MS: u64 = 500;
fn run_mouse(api: &mut Option<HidApi>, action: &MouseAction) -> Result<String, String> {
    match api.as_mut() {
        Some(a) => {
            let _ = a.refresh_devices();
            mouse_write(a, action)
        }
        None => Err("HID unavailable".into()),
    }
}
pub fn worker(mut c: Config, rx: Receiver<Command>, tx: Sender<Event>) {
    let started = Instant::now();
    let root = root();
    let data = root.join("battery-history.json");
    let mut history: Vec<Sample> = fs::read(&data)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    history.truncate(10080);
    let mut snapshot = Snapshot::default();
    let mut api = HidApi::new().ok();
    let mut hs: Option<Headset> = None;
    let mut kb: Option<Kb> = None;
    let mut board: Option<Board> = None;
    let mut board_here = false;
    let mut gpu: Option<Light> = None;
    let mut gate_m = AlertGate::default();
    let mut gate_h = AlertGate::default();
    let mut gate_k = AlertGate::default();
    let mut next_scan = Instant::now();
    let mut next_head = Instant::now() + Duration::from_secs(15);
    let mut next_proc = Instant::now();
    let mut next_publish = Instant::now();
    let mut core = false;
    let mut razer = false;
    let mut ngenuity = false;
    let mut rgb_app = false;
    let mut gcc = false;
    let mut last_sample = history.last().map(|s| s.time);
    let mut pressed = [f64::NEG_INFINITY; 94];
    let mut last_frame: Option<([[u8; 3]; 94], Instant)> = None;
    let mut last_active_query = c.headset_queries;
    loop {
        match rx.recv_timeout(match &kb {
            _ if board.is_some() && c.zones.iter().any(|z| zone_moves(&c, z)) => {
                Duration::from_millis(50)
            }
            _ if gpu.is_some() && zone_moves(&c, &c.gpu) => Duration::from_millis(50),
            Some(_) if animated(&c.kb_effect) => Duration::from_millis(50),
            Some(_) => Duration::from_millis(KEEPALIVE_MS),
            None => Duration::from_millis(750),
        }) {
            Ok(Command::Exit) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            Ok(Command::Refresh) => {
                next_scan = Instant::now();
                // Queries run 180 s apart, so next_head - 150 s is "30 s after the last one":
                // ask the headset now unless it was asked within the last 30 s.
                next_head = next_head.min(
                    next_head
                        .checked_sub(Duration::from_secs(150))
                        .unwrap_or_else(Instant::now),
                );
            }
            Ok(Command::MouseWrite(action)) => {
                let result = run_mouse(&mut api, &action);
                reply(&tx, &mut snapshot, "Mouse settings", result);
                next_publish = Instant::now();
            }
            Ok(Command::HeadsetStandby(min)) => {
                let result = match hs.as_mut() {
                    _ if razer => Err("Close the Razer app first.".into()),
                    Some(h) => h.standby(min),
                    None => Err("The headset receiver isn't available.".into()),
                };
                reply(&tx, &mut snapshot, "Razer Barracuda X", result);
                next_publish = Instant::now();
            }
            Ok(Command::KeyboardSave(profile, game)) => {
                let result = match api.as_mut() {
                    Some(a) => {
                        let _ = a.refresh_devices();
                        keyboard_save(a, &c, profile, game)
                    }
                    None => Err("HID unavailable".into()),
                };
                reply(&tx, &mut snapshot, "Keyboard profile", result);
                last_frame = None;
                next_publish = Instant::now();
            }
            Ok(Command::Settings(new)) => {
                let sync = mouse_sync_action(&new);
                if new.sync_mouse && (!c.sync_mouse || sync != mouse_sync_action(&c)) {
                    let result = run_mouse(&mut api, &sync);
                    reply(&tx, &mut snapshot, "Mouse sync", result);
                }
                c = new;
                next_publish = Instant::now();
                next_scan = Instant::now();
                next_proc = Instant::now();
                if c.headset_queries && !last_active_query {
                    next_head = Instant::now() + Duration::from_secs(15)
                }
                last_active_query = c.headset_queries;
            }
            _ => {}
        }
        let t = Instant::now();
        if t >= next_proc {
            let processes = process_names();
            core = processes
                .iter()
                .any(|s| s.contains("glorious") || s == "core.exe");
            razer = processes
                .iter()
                .any(|s| s.contains("razer") || s.contains("synapse"));
            ngenuity = processes
                .iter()
                .any(|s| s.contains("ngenuity") || s.contains("openrgb"));
            if ngenuity || !c.keyboard_rgb {
                kb = None;
            }
            rgb_app = processes
                .iter()
                .any(|s| s.contains("openrgb") || s == "signalrgb.exe");
            gcc = processes.iter().any(|s| s == "gcc.exe");
            // The last colors stay on until something else sets them or the PC restarts.
            if rgb_app || !c.board_rgb {
                board = None;
            }
            if rgb_app || !c.gpu_rgb {
                gpu = None;
            }
            next_proc = t + Duration::from_secs(5);
        }
        if t >= next_scan {
            if c.gpu_rgb && !rgb_app && gpu.is_none() {
                gpu = Light::open();
            }
            if api.is_none() {
                api = HidApi::new().ok()
            }
            if let Some(a) = api.as_mut() {
                if a.refresh_devices().is_ok() {
                    snapshot.message = "Hardware scan completed".into();
                    let inventory: Vec<_> = a.device_list().filter(|d| exact(d,0x048d,0x5711)||exact(d,0x03f0,0x098f)||exact(d,0x1532,0x0552)||d.vendor_id()==0x258a&&[0x2012,0x2023].contains(&d.product_id())).map(|d| {
                        let c=caps(d); serde_json::json!({"vid":format!("{:04X}",d.vendor_id()),"pid":format!("{:04X}",d.product_id()),"interface":d.interface_number(),"usage_page":format!("{:04X}",d.usage_page()),"usage":d.usage(),"input_report_length":c.map(|x|x.InputReportByteLength),"output_report_length":c.map(|x|x.OutputReportByteLength),"feature_report_length":c.map(|x|x.FeatureReportByteLength)})
                    }).collect();
                    if let Ok(json) = serde_json::to_vec_pretty(&inventory) {
                        let _ = fs::write(root.join("hardware-inventory.json"), json);
                    }

                    snapshot.mouse = mouse_read(a, core);
                    let kp = a.device_list().any(|d| exact(d, 0x03f0, 0x098f));
                    snapshot.keyboard = status(
                        kp,
                        if kp {
                            "Wired USB • no battery"
                        } else {
                            "USB interface not detected"
                        },
                    );
                    if !kp {
                        kb = None;
                    }
                    if c.keyboard_rgb && !ngenuity && kb.is_none() {
                        let list: Vec<_> = a
                            .device_list()
                            .filter(|d| {
                                keyboard_collection(d)
                                    && caps(d).is_some_and(|c| c.OutputReportByteLength == 65)
                            })
                            .collect();
                        if list.len() == 1 {
                            kb = open_raw(list[0], 0xC000_0000).map(Kb); // GENERIC_READ | GENERIC_WRITE
                        }
                        if kb.is_none() {
                            snapshot.keyboard.status = "RGB collection unavailable".into()
                        }
                    }
                    board_here = a.device_list().any(|d| exact(d, 0x048d, 0x5711));
                    if c.board_rgb && !rgb_app && board.is_none() {
                        board = Board::open(a);
                    }
                    let hp = a.device_list().any(|d| exact(d, 0x1532, 0x0552));
                    if !hp {
                        hs = None;
                        snapshot.headset = status(false, "USB receiver not detected")
                    } else if razer {
                        hs = None;
                        snapshot.headset = Reading {
                            paused: Some("Razer software"),
                            ..status(true, "Razer software running — query paused")
                        }
                    } else if hs.is_none() {
                        hs = Headset::open(a);
                        snapshot.headset = status(true, "Receiver present • waiting for telemetry");
                        if hs.is_none() {
                            snapshot.headset.status =
                                "Receiver present • vendor HID unavailable".into()
                        }
                    }
                } else {
                    snapshot.message = "HID refresh failed".into()
                }
            } else {
                snapshot.message = "HID initialization failed".into()
            }
            next_scan = t + Duration::from_secs(c.interval);
        }
        if let Some(h) = hs.as_mut() {
            if !h.passive() {
                hs = None;
                snapshot.headset = status(true, "HID reader unavailable");
            } else {
                if c.headset_queries && !razer && t >= next_head {
                    h.query();
                    next_head = t + Duration::from_secs(180);
                }
                snapshot.headset = h.reading.clone();
                if snapshot.headset.updated > 0
                    && now().saturating_sub(snapshot.headset.updated) > 600
                {
                    snapshot.headset.percent = None;
                    snapshot.headset.status = "Last battery report is stale".into()
                }
            }
        }
        if let Some(d) = kb.as_ref() {
            let secs = started.elapsed().as_secs_f64();
            if reactive(&c.kb_effect) {
                poll_keys(&mut pressed, secs)
            }
            let frame = keyboard_colors(&c, secs, &pressed);
            // Unchanged frames are only resent as a keepalive, not 20 times a second.
            let due = last_frame.as_ref().map_or(true, |(f, at)| {
                *f != frame || at.elapsed() >= Duration::from_millis(KEEPALIVE_MS - 50)
            });
            if !due {
            } else if keyboard_send(d, &frame) {
                last_frame = Some((frame, Instant::now()));
                snapshot.keyboard.status = "Live RGB active".into()
            } else {
                kb = None;
                // The next scan opens the keyboard again, e.g. after a replug or sleep.
                snapshot.keyboard.status = "RGB write failed • retrying at the next scan".into()
            }
        }
        if let Some(b) = board.as_mut() {
            // On failure the next scan opens it again.
            if !b.show(zone_colors(&c, started.elapsed().as_secs_f64())) {
                board = None;
            }
        }
        if let Some(g) = gpu.as_mut() {
            if !g.show(zone_color(&c, &c.gpu, started.elapsed().as_secs_f64())) {
                gpu = None;
            }
        }
        if t >= next_publish {
            let gcc_note = "On. Gigabyte Control Center is open: don't use its RGB page";
            let paused = "Paused: OpenRGB or SignalRGB is running";
            let retrying = "Not answering, retrying at the next scan";
            snapshot.gpu = status(
                true,
                match (&gpu, c.gpu_rgb) {
                    (_, false) => "Off",
                    _ if rgb_app => paused,
                    (None, _) => retrying,
                    _ if gcc => gcc_note,
                    _ => "On",
                },
            );
            snapshot.board = status(
                board_here,
                match (&board, c.board_rgb) {
                    _ if !board_here => "Not detected",
                    (_, false) => "Off",
                    _ if rgb_app => paused,
                    (None, _) => retrying,
                    _ if gcc => gcc_note,
                    _ => "On",
                },
            );
            for (title, reading, gate) in [
                ("Glorious Model D", &snapshot.mouse, &mut gate_m),
                ("Razer Barracuda X", &snapshot.headset, &mut gate_h),
                ("HyperX Alloy Origins Core", &snapshot.keyboard, &mut gate_k),
            ] {
                for (kind, msg) in gate.update(reading, &c) {
                    let _ = tx.send(Event::Alert(kind, title.into(), msg));
                }
            }
            append(&mut history, "mouse", &snapshot.mouse);
            append(&mut history, "headset", &snapshot.headset);
            if last_sample != history.last().map(|s| s.time) {
                persist_history(&data, &history);
                last_sample = history.last().map(|s| s.time);
            }
            snapshot.mouse_est = estimate(&history, "mouse");
            snapshot.headset_est = estimate(&history, "headset");
            if tx.send(Event::Snapshot(snapshot.clone())).is_err() {
                break;
            }
            next_publish = t + Duration::from_secs(3);
        }
    }
    persist_history(&data, &history);
}
#[cfg(test)]
mod history_tests {
    use super::*;
    #[test]
    fn repeats_are_thinned() {
        let mut s = Vec::new();
        let mut at = |time, percent, cable| {
            append(
                &mut s,
                "mouse",
                &Reading {
                    present: true,
                    percent: Some(percent),
                    cable: Some(cable),
                    updated: time,
                    ..Default::default()
                },
            );
            s.len()
        };
        assert_eq!(at(1000, 80, false), 1);
        assert_eq!(at(1060, 80, false), 1); // repeat
        assert_eq!(at(1120, 79, false), 2); // changed
        assert_eq!(at(1180, 79, true), 3); // cable changed
        assert_eq!(at(1780, 79, true), 4); // still the same after 10 minutes
    }
}
#[cfg(test)]
mod lighting_tests {
    use super::*;
    /// Lights each real zone differently, to see which is which: cargo test -- --ignored
    /// Header 1 red, 2 green, 3 blue, RGB strip header yellow, chipset purple, I/O cover white.
    #[test]
    #[ignore]
    fn show_motherboard_zones() {
        let mut b = Board::open(&HidApi::new().unwrap()).expect("no lighting chip");
        let colors = [
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
            [255, 160, 0],
            [160, 0, 255],
            [255, 255, 255],
        ];
        assert!(b.show(colors));
    }
    #[test]
    fn motherboard_zones() {
        let mut c = Config {
            color: "FF0000".into(),
            brightness: 100,
            kb_effect: "perkey".into(),
            keys: [(0, "00FF00".into())].into(),
            ..Default::default()
        };
        c.validate();
        // Synced zones use the main color, not the painted keys.
        assert_eq!(zone_colors(&c, 0.0), [[255, 0, 0]; 6]);
        assert!(!zone_moves(&c, &c.gpu));
        assert_eq!(zone_color(&c, &c.gpu, 0.0), [255, 0, 0]);
        // A zone with its own look ignores the keyboard's, LEDs-off included.
        c.zones[2] = Zone {
            sync: false,
            color: "0000FF".into(),
            brightness: 50,
            ..Default::default()
        };
        c.zones[3] = Zone {
            sync: false,
            effect: "off".into(),
            ..Default::default()
        };
        let z = zone_colors(&c, 0.0);
        assert_eq!((z[1], z[2], z[3]), ([255, 0, 0], [0, 0, 127], [0; 3]));
        c.rgb_enabled = false;
        let z = zone_colors(&c, 0.0);
        assert_eq!((z[1], z[2]), ([0; 3], [0, 0, 127]));
        // Moving effects run in step with the keyboard.
        c.rgb_enabled = true;
        c.kb_effect = "breathing".into();
        assert!(zone_moves(&c, &c.zones[0]) && !zone_moves(&c, &c.zones[2]));
        let keys = keyboard_colors(&c, 0.7, &[f64::NEG_INFINITY; 94]);
        assert_eq!(zone_colors(&c, 0.7)[0], keys[0]);
    }
    #[test]
    fn effects_and_sync() {
        let mut c = Config {
            color: "FF0000".into(),
            brightness: 50,
            keys: [(26, "00FF00".into())].into(),
            ..Default::default()
        };
        let idle = [f64::NEG_INFINITY; 94];
        // Static ignores painted keys; Per-key shows them.
        assert_eq!(keyboard_colors(&c, 0.0, &idle)[26], [127, 0, 0]);
        c.kb_effect = "perkey".into();
        let f = keyboard_colors(&c, 0.0, &idle);
        assert_eq!((f[0], f[26]), ([127, 0, 0], [0, 127, 0]));
        let solid = MouseAction::Lighting {
            effect: 4,
            colors: vec![[255, 0, 0]],
            rate: 50,
            brightness: 50,
            wireless: None,
        };
        assert_eq!(mouse_sync_action(&c), solid);
        // Fade lights only the pressed key, and the key goes dark once its time runs out.
        c.kb_effect = "fade".into();
        let mut keys = idle;
        keys[26] = 1.0;
        let f = keyboard_colors(&c, 1.0, &keys);
        assert_eq!((f[26], f[27]), ([127, 0, 0], [0, 0, 0]));
        assert_eq!(keyboard_colors(&c, 9.0, &keys)[26], [0, 0, 0]);
        // Explosion reaches S's neighbour D a moment after the press.
        c.kb_effect = "explosion".into();
        assert_ne!(keyboard_colors(&c, 1.1, &keys)[28], [0, 0, 0]);
        c.kb_effect = "sun".into();
        assert!(matches!(
            mouse_sync_action(&c),
            MouseAction::Lighting { effect: 3, .. }
        ));
        c.kb_effect = "breathing".into();
        assert_eq!(keyboard_colors(&c, 0.0, &idle)[0], [0, 0, 0]);
        c.kb_effect = "wave".into();
        let f = keyboard_colors(&c, 0.0, &idle);
        assert_ne!(f[0], f[55]); // Esc and Pause sit at opposite ends of the wave
        c.rgb_enabled = false;
        assert_eq!(keyboard_colors(&c, 3.0, &idle), [[0, 0, 0]; 94]);
        assert!(matches!(
            mouse_sync_action(&c),
            MouseAction::Lighting { effect: 0, .. }
        ));
    }
}
