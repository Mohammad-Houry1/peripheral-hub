//! Glorious (Sinowealth) mice: battery, settings, and keeping their lighting in step.
use super::*;

pub fn mouse_collection(d: &DeviceInfo) -> bool {
    MICE.iter()
        .any(|m| m.full && m.usb.iter().any(|id| id.is(d)))
        && d.interface_number() == 2
        && [0xff00, 0xff01, 0xffff].contains(&d.usage_page())
}
pub fn mouse_write(api: &HidApi, actions: &[MouseAction]) -> Result<String, String> {
    if process_names()
        .iter()
        .any(|p| p.contains("glorious") || p == "core.exe" || p.contains("openrgb"))
    {
        return Err("Close Glorious CORE and OpenRGB before writing settings.".into());
    }
    let Some(reports) = mouse_reports(actions) else {
        return Err("Unsupported mouse setting.".into());
    };
    let ids = hardware::plugged(&MICE, true, api).map(|m| &m.usb);
    for id in ids.into_iter().flatten() {
        let list: Vec<_> = api
            .device_list()
            .filter(|d| {
                mouse_collection(d)
                    && id.is(d)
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
        return Ok("Sent. The mouse can't confirm changes, so check that it took them.".into());
    }
    Err("The mouse didn't answer. Wake it or connect its USB cable, then try again.".into())
}
pub fn mouse_read(api: &HidApi, conflict: bool) -> Reading {
    let Some(mouse) = hardware::plugged(&MICE, true, api) else {
        return status(false, "USB interface not detected");
    };
    if conflict {
        return Reading {
            paused: Some("Glorious CORE"),
            ..status(true, "Glorious CORE running — query paused")
        };
    }
    let ids = [
        (mouse.usb[0], "Wired response"),
        (mouse.usb[1], "Wireless response"),
    ];
    for (id, response) in ids {
        for d in api.device_list().filter(|d| {
            mouse_collection(d)
                && id.is(d)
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
                        status: response.into(),
                        updated: now(),
                        ..Default::default()
                    };
                }
            }
        }
    }
    status(true, "USB present • battery unavailable / sleeping")
}
/// The mouse's closest onboard match for the keyboard lighting. Per-key and the key-press
/// effects become Solid in the main color.
pub fn mouse_sync_action(c: &Config) -> MouseAction {
    let color = rgb(&c.color).unwrap_or([139, 92, 246]);
    let (effect, colors) = match c.kb_effect.as_str() {
        _ if c.lights_off || !c.rgb_enabled || c.brightness == 0 => (0, vec![]),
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
pub fn run_mouse(api: &mut Option<HidApi>, actions: &[MouseAction]) -> Result<String, String> {
    match api.as_mut() {
        Some(a) => {
            let _ = a.refresh_devices();
            mouse_write(a, actions)
        }
        None => Err("HID unavailable".into()),
    }
}
/// What the mouse should have: the profile's settings, with its light following along if it's synced.
/// Lights off needs a light of its own to go back to: the mouse can't be asked what it shows now.
pub fn mouse_wanted(c: &Config) -> Vec<MouseAction> {
    let mut all = c.mouse.clone();
    let own = all
        .iter()
        .any(|a| matches!(a, MouseAction::Lighting { .. }));
    if c.sync_mouse || c.lights_off && own {
        mouse_sync_action(c).put(&mut all);
    }
    all
}
/// Gives the mouse what the active profile asks for. A write that fails, usually because the mouse
/// sleeps, is tried again when the mouse next answers a scan.
#[derive(Default)]
pub struct MouseSync {
    /// What the mouse took last, as far as the app knows.
    pub sent: Vec<MouseAction>,
    /// What it didn't take, and was already told about.
    pub failed: Vec<MouseAction>,
}
impl MouseSync {
    fn missing(&self, c: &Config) -> Vec<MouseAction> {
        let mut all = mouse_wanted(c);
        all.retain(|a| !self.sent.contains(a));
        all
    }
    fn send(
        &mut self,
        actions: Vec<MouseAction>,
        send: impl FnOnce(&[MouseAction]) -> Result<String, String>,
    ) -> Result<String, String> {
        let result = send(&actions);
        // After a failure the mouse may have either value.
        self.sent
            .retain(|a| !actions.iter().any(|b| a.same_kind(b)));
        if result.is_ok() {
            self.sent.extend(actions);
            self.failed.clear();
        } else {
            self.failed = actions;
        }
        result
    }
    /// Sends what the mouse doesn't have yet. None if there is nothing new to send.
    pub fn changed(
        &mut self,
        c: &Config,
        send: impl FnOnce(&[MouseAction]) -> Result<String, String>,
    ) -> Option<Result<String, String>> {
        let actions = self.missing(c);
        if actions.is_empty() || actions == self.failed {
            return None;
        }
        Some(self.send(actions, send))
    }
    /// Tries again. Only success is returned: the failure was already reported.
    pub fn retry(
        &mut self,
        c: &Config,
        awake: bool,
        send: impl FnOnce(&[MouseAction]) -> Result<String, String>,
    ) -> Option<Result<String, String>> {
        let actions = self.missing(c);
        if !awake || actions.is_empty() {
            return None;
        }
        Some(self.send(actions, send)).filter(Result::is_ok)
    }
}
