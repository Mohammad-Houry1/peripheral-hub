use crate::{audio::Control, protocol::MouseAction};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// A saved setup: all lighting and the mouse's settings. The active one mirrors Config's live values.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub name: String,
    pub color: String,
    pub brightness: u8,
    pub rgb_enabled: bool,
    pub kb_effect: String,
    pub kb_speed: u8,
    pub keys: BTreeMap<u8, String>,
    /// Profiles from before 0.4 don't have these four; they take over what is live.
    pub mouse: Vec<MouseAction>,
    pub sync_mouse: Option<bool>,
    pub zones: Option<Vec<Zone>>,
    pub gpu: Option<Zone>,
    pub device_looks: BTreeMap<String, Zone>,
}
impl Profile {
    /// Fills in what this profile doesn't say yet with the live values.
    fn complete(&mut self, live: &Profile) {
        self.sync_mouse = self.sync_mouse.or(live.sync_mouse);
        fix_zones(
            self.zones
                .get_or_insert_with(|| live.zones.clone().unwrap_or_default()),
        );
        self.gpu
            .get_or_insert_with(|| live.gpu.clone().unwrap_or_default())
            .fix();
        self.device_looks.values_mut().for_each(Zone::fix);
        fix_mouse(&mut self.mouse);
        // The mouse can't be asked for its settings, so the first value chosen counts for all.
        for a in &live.mouse {
            if !self.mouse.iter().any(|b| a.same_kind(b)) {
                self.mouse.push(a.clone());
            }
        }
    }
}
/// One valid setting of each kind.
fn fix_mouse(list: &mut Vec<MouseAction>) {
    for a in std::mem::take(list) {
        if a.reports().is_some() {
            a.put(list);
        }
    }
}
/// The most zones a motherboard can have. Every config has a look for each, used or not.
pub const ZONES: usize = 8;
fn fix_zones(zones: &mut Vec<Zone>) {
    zones.resize_with(ZONES, Zone::default);
    zones.iter_mut().for_each(Zone::fix);
}
pub const KB_EFFECTS: [&str; 12] = [
    "static",
    "perkey",
    "breathing",
    "spectrum",
    "wave",
    "confetti",
    "swipe",
    "sun",
    "twilight",
    "fade",
    "explosion",
    "flame",
];
/// Effects a motherboard zone can have of its own; a zone is one color at a time.
pub const ZONE_EFFECTS: [&str; 6] = ["off", "static", "breathing", "spectrum", "sun", "twilight"];
/// One motherboard lighting zone: follows the keyboard's look, or has its own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Zone {
    pub sync: bool,
    pub effect: String,
    pub color: String,
    pub brightness: u8,
    pub speed: u8,
}
impl Zone {
    fn fix(&mut self) {
        if !ZONE_EFFECTS.contains(&self.effect.as_str()) {
            self.effect = "static".into();
        }
        if rgb(&self.color).is_none() {
            self.color = Zone::default().color;
        }
        self.brightness = self.brightness.min(100);
        self.speed = self.speed.min(100);
    }
}
impl Default for Zone {
    fn default() -> Self {
        Self {
            sync: true,
            effect: "static".into(),
            color: "8B5CF6".into(),
            brightness: 100,
            speed: 50,
        }
    }
}
/// How fast the graphics card's fans turn while the app controls them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fans {
    pub on: bool,
    /// Follow the curve instead of one speed.
    pub by_heat: bool,
    pub speed: u8,
    /// Percent at each of FAN_HEAT.
    pub curve: Vec<u8>,
}
/// The temperatures in °C that the fan curve has a speed for.
pub const FAN_HEAT: [u16; 5] = [40, 50, 60, 70, 80];
impl Fans {
    pub fn fix(&mut self) {
        self.speed = self.speed.min(100);
        if self.curve.len() != FAN_HEAT.len() {
            self.curve = Fans::default().curve;
        }
        self.curve.iter_mut().for_each(|s| *s = (*s).min(100));
    }
}
impl Default for Fans {
    fn default() -> Self {
        Self {
            on: false,
            by_heat: true,
            speed: 50,
            curve: vec![30, 35, 45, 65, 85],
        }
    }
}
/// A key combination that works in any program.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shortcut {
    /// Windows' MOD_ flags: 1 Alt, 2 Ctrl, 4 Shift.
    pub mods: u8,
    /// Windows virtual-key code.
    pub key: u8,
    /// What to call it, like "Ctrl + Alt + L".
    pub label: String,
}
/// What a shortcut can do.
pub const SHORTCUTS: [&str; 3] = ["lights", "next", "previous"];
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub low: u8,
    pub critical: u8,
    pub interval: u64,
    pub quiet: bool,
    pub headset_queries: bool,
    pub keyboard_rgb: bool,
    pub rgb_enabled: bool,
    pub color: String,
    pub brightness: u8,
    pub startup: bool,
    pub profile: String,
    pub profiles: Vec<Profile>,
    /// Keyboard effect (one of KB_EFFECTS), its speed 0-100, and per-key colors by LED value (Per-key only).
    pub kb_effect: String,
    pub kb_speed: u8,
    pub keys: BTreeMap<u8, String>,
    /// Mirror keyboard lighting onto the mouse's onboard lighting whenever it changes.
    pub sync_mouse: bool,
    /// Control the motherboard's lighting while the app runs, one entry per zone of this board.
    pub board_rgb: bool,
    /// Control the graphics card's light while the app runs.
    pub gpu_rgb: bool,
    pub gpu: Zone,
    pub zones: Vec<Zone>,
    /// Everything the app can light stays dark until this is off again.
    pub lights_off: bool,
    /// Settings chosen for the mouse, at most one of each kind. Missing ones were never set here.
    pub mouse: Vec<MouseAction>,
    /// Control the lights of every other device, and the looks of those that don't follow along.
    pub devices_rgb: bool,
    pub device_looks: BTreeMap<String, Zone>,
    /// Control the lights on the memory. Its look is the device look called RAM.
    pub ram_rgb: bool,
    pub shortcuts: BTreeMap<String, Shortcut>,
    pub fans: Fans,
    /// Ask GitHub for a newer version when the dashboard opens.
    pub check_updates: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            low: 20,
            critical: 10,
            interval: 60,
            quiet: false,
            headset_queries: false,
            keyboard_rgb: false,
            rgb_enabled: true,
            color: "8B5CF6".into(),
            brightness: 50,
            startup: false,
            profile: "Main".into(),
            profiles: Vec::new(),
            kb_effect: "static".into(),
            kb_speed: 50,
            keys: BTreeMap::new(),
            sync_mouse: false,
            board_rgb: false,
            gpu_rgb: false,
            gpu: Zone::default(),
            zones: Vec::new(),
            lights_off: false,
            mouse: Vec::new(),
            devices_rgb: false,
            device_looks: BTreeMap::new(),
            ram_rgb: false,
            shortcuts: BTreeMap::new(),
            fans: Fans::default(),
            check_updates: true,
        }
    }
}
impl Config {
    pub fn validate(&mut self) {
        self.low = self.low.clamp(5, 90);
        self.critical = self.critical.clamp(1, self.low - 1);
        self.interval = self.interval.clamp(60, 600);
        self.brightness = self.brightness.min(100);
        if rgb(&self.color).is_none() {
            self.color = "8B5CF6".into();
        }
        if !KB_EFFECTS.contains(&self.kb_effect.as_str()) {
            self.kb_effect = "static".into();
        }
        self.kb_speed = self.kb_speed.min(100);
        self.keys.retain(|k, v| *k < 94 && rgb(v).is_some());
        fix_zones(&mut self.zones);
        self.gpu.fix();
        self.device_looks.values_mut().for_each(Zone::fix);
        fix_mouse(&mut self.mouse);
        self.fans.fix();
        let mut taken = std::collections::HashSet::new();
        self.shortcuts.retain(|action, s| {
            SHORTCUTS.contains(&action.as_str())
                // Without Alt or Ctrl it would take a normal key away from every program.
                && s.mods & 3 != 0
                && s.mods < 8
                && s.key > 0
                && taken.insert((s.mods, s.key))
        });
        // Main always exists and comes first; names are unique; the active profile holds the live values.
        let mut seen = std::collections::HashSet::new();
        self.profiles.retain(|p| {
            let n = p.name.trim();
            !n.is_empty() && n.chars().count() <= 32 && seen.insert(n.to_lowercase())
        });
        for p in &mut self.profiles {
            p.name = p.name.trim().into();
        }
        if !self.profiles.iter().any(|p| p.name == "Main") {
            self.profiles.insert(0, self.lighting("Main"));
        }
        self.profiles.truncate(12);
        if !self.profiles.iter().any(|p| p.name == self.profile) {
            self.profile = "Main".into();
        }
        let live = self.lighting(&self.profile);
        if let Some(p) = self.profiles.iter_mut().find(|p| p.name == live.name) {
            *p = live.clone();
        }
        for p in &mut self.profiles {
            p.complete(&live);
        }
    }
    /// Makes a saved profile the active one; false if there is none with this name.
    pub fn use_profile(&mut self, name: &str) -> bool {
        let Some(p) = self.profiles.iter().find(|p| p.name == name).cloned() else {
            return false;
        };
        self.profile = p.name;
        self.color = p.color;
        self.brightness = p.brightness;
        self.rgb_enabled = p.rgb_enabled;
        self.kb_effect = p.kb_effect;
        self.kb_speed = p.kb_speed;
        self.keys = p.keys;
        self.mouse = p.mouse;
        self.sync_mouse = p.sync_mouse.unwrap_or(self.sync_mouse);
        self.zones = p.zones.unwrap_or(std::mem::take(&mut self.zones));
        self.gpu = p.gpu.unwrap_or(std::mem::take(&mut self.gpu));
        self.device_looks = p.device_looks;
        true
    }
    /// Whether switching profiles changes anything on this PC.
    pub fn profile_shows(&self) -> bool {
        self.keyboard_rgb
            || self.sync_mouse
            || self.board_rgb
            || self.gpu_rgb
            || self.devices_rgb
            || self.ram_rgb
            || !self.mouse.is_empty()
    }
    /// The live values as a profile with this name.
    pub fn lighting(&self, name: &str) -> Profile {
        Profile {
            name: name.into(),
            color: self.color.clone(),
            brightness: self.brightness,
            rgb_enabled: self.rgb_enabled,
            kb_effect: self.kb_effect.clone(),
            kb_speed: self.kb_speed,
            keys: self.keys.clone(),
            mouse: self.mouse.clone(),
            sync_mouse: Some(self.sync_mouse),
            zones: Some(self.zones.clone()),
            gpu: Some(self.gpu.clone()),
            device_looks: self.device_looks.clone(),
        }
    }
    /// Switches to the profile this many places further on, going round at the ends.
    pub fn step_profile(&mut self, by: isize) {
        let at = self.profiles.iter().position(|p| p.name == self.profile);
        let next = at.unwrap_or(0) as isize + by;
        let next = next.rem_euclid(self.profiles.len().max(1) as isize);
        if let Some(name) = self.profiles.get(next as usize).map(|p| p.name.clone()) {
            self.use_profile(&name);
        }
    }
    /// Whether these settings start controlling hardware the old ones left alone.
    pub fn needs_consent(&self, old: &Config) -> bool {
        // A saved profile could only get these with consent, so switching to it doesn't ask again.
        let mouse =
            |c: &Config| !c.mouse.is_empty() || c.profiles.iter().any(|p| !p.mouse.is_empty());
        let synced =
            |c: &Config| c.sync_mouse || c.profiles.iter().any(|p| p.sync_mouse == Some(true));
        self.headset_queries && !old.headset_queries
            || self.keyboard_rgb && !old.keyboard_rgb
            || self.board_rgb && !old.board_rgb
            || self.gpu_rgb && !old.gpu_rgb
            || self.devices_rgb && !old.devices_rgb
            || self.ram_rgb && !old.ram_rgb
            || self.fans.on && !old.fans.on
            || mouse(self) && !mouse(old)
            || synced(self) && !synced(old)
    }
}
pub fn rgb(s: &str) -> Option<[u8; 3]> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 || !s.is_ascii() {
        return None;
    }
    let n = u32::from_str_radix(s, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}
pub fn root() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("PeripheralHub")
}
pub fn load_config(p: &Path) -> Config {
    let mut c: Config = match fs::read(p) {
        Ok(s) => serde_json::from_slice(&s).unwrap_or_else(|_| {
            // Keep the unreadable file: the next save would overwrite it.
            let _ = fs::copy(p, p.with_extension("damaged.json"));
            Config::default()
        }),
        Err(_) => Config::default(),
    };
    c.validate();
    c
}
pub fn save_config(p: &Path, c: &Config) -> std::io::Result<()> {
    write_atomic(p, &serde_json::to_vec_pretty(c)?)
}
/// Writes a temporary file and swaps it in, so a crash leaves the old file or the new one.
pub fn write_atomic(p: &Path, data: &[u8]) -> std::io::Result<()> {
    let tmp = p.with_extension("tmp");
    let mut f = fs::File::create(&tmp)?;
    f.write_all(data)?;
    f.sync_all()?;
    drop(f);
    fs::rename(&tmp, p)
}
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
/// What a piece of hardware is, for the dashboard.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Model {
    pub brand: String,
    pub name: String,
    pub connection: Option<String>,
    pub hours: Option<u16>,
    /// The app has all its settings, not only lights and battery.
    pub full: bool,
    /// It tells the app its battery level.
    pub battery: bool,
    /// The app can set its DPI, polling rate, buttons or keys.
    pub tunes: bool,
    /// The names of a motherboard's lights.
    pub zones: Vec<String>,
    /// The effects a graphics card can play, if it can't show them all.
    pub effects: &'static [&'static str],
}
#[derive(Clone, Debug, Default, Serialize)]
pub struct Reading {
    /// Once found.
    pub model: Option<Model>,
    pub present: bool,
    pub percent: Option<u8>,
    pub cable: Option<bool>,
    pub status: String,
    pub updated: u64,
    /// The maker's software that keeps the app from reading this device, if it is running.
    pub paused: Option<&'static str>,
    /// What can be set on a headset that has no page of its own.
    pub controls: Vec<Control>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sample {
    pub time: u64,
    pub device: String,
    pub percent: u8,
    pub cable: Option<bool>,
}
/// Hours left at the drain rate of the past week's wireless use. Time the device wasn't
/// reporting (asleep, off, PC off) doesn't count, nor does the plateau at 100%.
pub fn estimate(samples: &[Sample], device: &str) -> Option<f64> {
    let s: Vec<&Sample> = samples.iter().filter(|s| s.device == device).collect();
    let last = s.last()?;
    if last.cable != Some(false) {
        return None;
    }
    let (mut active, mut drop) = (0u64, 0i64);
    for w in s.windows(2) {
        let (a, b) = (w[0], w[1]);
        let gap = b.time.saturating_sub(a.time);
        if last.time.saturating_sub(a.time) > 7 * 24 * 3600
            || a.cable != Some(false)
            || b.cable != Some(false)
            || a.percent == 100
            || b.percent >= a.percent + WOBBLE
            || gap > 45 * 60
        {
            continue;
        }
        active += gap;
        drop += a.percent as i64 - b.percent as i64;
    }
    if active < 3600 || drop < 5 {
        return None;
    }
    Some((last.percent as f64 * active as f64 / (3600.0 * drop as f64)).min(240.0))
}
#[derive(Default)]
pub struct AlertGate {
    band: u8,
    plugged: Option<bool>,
    full: bool,
    present: Option<bool>,
    paused: bool,
}
/// Readings wobble by a percent or two; only a rise of this much counts as a recharge.
const WOBBLE: u8 = 3;
impl AlertGate {
    /// New alerts as (kind, message); the dashboard picks an icon by kind.
    pub fn update(&mut self, r: &Reading, c: &Config) -> Vec<(&'static str, String)> {
        let mut a = Vec::new();
        if self.present.is_some_and(|prev| prev != r.present) {
            a.push(if r.present {
                ("device", "Plugged in and accounted for.".into())
            } else {
                (
                    "warning",
                    "Lost track of it. Check the USB connection.".into(),
                )
            })
        }
        self.present = Some(r.present);
        if let (Some(app), false) = (r.paused, self.paused) {
            a.push((
                "warning",
                format!("Battery alerts are paused while {app} is running. Close it to resume."),
            ))
        }
        self.paused = r.paused.is_some();
        if let Some(v) = r.percent {
            let level = |v: u8| {
                if v <= c.critical {
                    2
                } else if v <= c.low {
                    1
                } else {
                    0
                }
            };
            let band = level(v);
            if band <= self.band {
                self.band = self.band.min(level(v.saturating_sub(WOBBLE)));
            } else if r.cable != Some(true) {
                let msg = if band == 2 {
                    format!("{v}% left. Running on fumes, plug it in now.")
                } else {
                    format!("{v}% left. Find the cable soon.")
                };
                a.push(("battery", msg));
                self.band = band;
            }
            // Once per charge, and only while the cable is in.
            if r.cable != Some(true) {
                self.full = false;
            } else if v == 100 && !self.full {
                a.push((
                    "battery",
                    "Says it's at 100%. Unplug whenever you like.".into(),
                ));
                self.full = true;
            }
        }
        if let Some(b) = r.cable {
            if self.plugged.is_some_and(|prev| prev != b) {
                let msg = if b {
                    "Cable in."
                } else {
                    "Cable out. Back on battery."
                };
                a.push(("battery", msg.into()))
            }
            self.plugged = Some(b)
        }
        a
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thresholds_dedupe() {
        let c = Config::default();
        let mut g = AlertGate::default();
        let mut r = Reading {
            present: true,
            percent: Some(19),
            ..Default::default()
        };
        assert_eq!(g.update(&r, &c).len(), 1);
        assert!(g.update(&r, &c).is_empty());
        r.percent = Some(9);
        assert_eq!(g.update(&r, &c).len(), 1);
        r.percent = None;
        assert!(g.update(&r, &c).is_empty());
    }
    /// Feeds (percent, on cable) readings through one gate and counts the alerts matching `text`.
    fn alerts(readings: &[(u8, bool)], text: &str) -> usize {
        let mut g = AlertGate::default();
        readings
            .iter()
            .flat_map(|&(percent, cable)| {
                let r = Reading {
                    present: true,
                    percent: Some(percent),
                    cable: Some(cable),
                    ..Default::default()
                };
                g.update(&r, &Config::default())
            })
            .filter(|(_, m)| m.contains(text))
            .count()
    }
    #[test]
    fn wobbling_battery_alerts_once() {
        let wobble = [21, 20, 21, 20, 22, 19, 23, 20].map(|p| (p, false));
        assert_eq!(alerts(&wobble, "left"), 1);
        let critical = [11, 10, 11, 10, 13, 9].map(|p| (p, false));
        assert_eq!(alerts(&critical, "left"), 2); // low at 11, critical at 10
                                                  // A real recharge arms the alert again.
        assert_eq!(
            alerts(&[(20, false), (60, true), (60, false), (20, false)], "left"),
            2
        );
        // Low while charging stays silent until the cable comes out.
        assert_eq!(alerts(&[(15, true), (16, true)], "left"), 0);
        assert_eq!(alerts(&[(15, true), (16, false)], "left"), 1);
    }
    #[test]
    fn full_only_on_the_cable() {
        assert_eq!(
            alerts(&[(100, false), (99, false), (100, false)], "100%"),
            0
        );
        assert_eq!(
            alerts(&[(99, true), (100, true), (99, true), (100, true)], "100%"),
            1
        );
        assert_eq!(alerts(&[(100, true), (100, false), (100, true)], "100%"), 2);
    }
    #[test]
    fn paused_monitoring_alerts_once() {
        let c = Config::default();
        let mut g = AlertGate::default();
        let mut r = Reading {
            present: true,
            paused: Some("Glorious CORE"),
            ..Default::default()
        };
        assert!(g.update(&r, &c)[0].1.contains("Glorious CORE"));
        assert!(g.update(&r, &c).is_empty());
        r.paused = None;
        assert!(g.update(&r, &c).is_empty());
        r.paused = Some("Glorious CORE");
        assert_eq!(g.update(&r, &c).len(), 1);
    }
    #[test]
    fn config_and_priority() {
        let mut c = Config {
            low: 0,
            critical: 99,
            interval: 0,
            ..Default::default()
        };
        c.validate();
        assert_eq!((c.low, c.critical, c.interval), (5, 4, 60));
        assert_eq!((c.profile.as_str(), c.profiles.len()), ("Main", 1));
        let mut c = Config {
            profile: "Desk".into(),
            brightness: 80,
            profiles: vec![
                Profile {
                    name: " Desk ".into(),
                    ..Default::default()
                },
                Profile {
                    name: "desk".into(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        c.validate();
        let names: Vec<_> = c.profiles.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Main", "Desk"]);
        assert_eq!(c.profiles[1].brightness, 80);
        // Switching profiles loads the saved lighting; an unknown name changes nothing.
        c.profiles[0].kb_effect = "wave".into();
        assert!(c.use_profile("Main"));
        assert_eq!((c.profile.as_str(), c.kb_effect.as_str()), ("Main", "wave"));
        assert!(!c.use_profile("Gone"));
        // The limit is 32 letters, not bytes: this Arabic name is 25 characters but 47 bytes.
        let arabic = "ملف الألعاب الليلي الجديد";
        assert!(arabic.len() > 32);
        c.profiles[1].name = arabic.into();
        c.validate();
        assert_eq!(c.profiles[1].name, arabic);
        assert_eq!(c.profile, "Main");
        let mut c = Config {
            kb_effect: "disco".into(),
            keys: [
                (3, "FF0000".into()),
                (94, "FF0000".into()),
                (5, "nope".into()),
            ]
            .into(),
            ..Default::default()
        };
        c.validate();
        assert_eq!((c.kb_effect.as_str(), c.keys.len()), ("static", 1));
        // Settings from before motherboard lighting get every zone, synced; bad values are fixed.
        assert_eq!(c.zones, vec![Zone::default(); ZONES]);
        assert!(!c.profile_shows());
        c.gpu_rgb = true;
        assert!(c.profile_shows());
        c.gpu_rgb = false;
        c.gpu.effect = "disco".into();
        c.board_rgb = true;
        assert!(c.profile_shows());
        c.zones[1].effect = "disco".into();
        c.zones[1].color = "nope".into();
        c.zones[1].brightness = 200;
        c.zones.push(Zone::default());
        c.validate();
        assert_eq!(c.gpu, Zone::default());
        assert_eq!(c.zones, vec![Zone::default(); ZONES]);
        assert_eq!(rgb("#ff00ff"), Some([255, 0, 255]));
        assert!(rgb("🦀aa").is_none())
    }
    #[test]
    fn profiles_hold_everything() {
        let dpi = |n| MouseAction::Dpi {
            stages: vec![n],
            colors: vec![[1, 2, 3]],
            active: 1,
        };
        let own = Zone {
            sync: false,
            color: "0000FF".into(),
            ..Default::default()
        };
        let mut c = Config {
            mouse: vec![dpi(800)],
            gpu: own.clone(),
            // Saved before profiles held more than keyboard lighting.
            profiles: vec![Profile {
                name: "Desk".into(),
                color: "FF0000".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        c.validate();
        assert!(c.use_profile("Desk"));
        assert_eq!((&c.mouse, &c.gpu), (&vec![dpi(800)], &own));
        c.mouse = vec![dpi(1600), MouseAction::Polling(500)];
        c.sync_mouse = true;
        c.gpu = Zone::default();
        c.zones[1] = own.clone();
        c.device_looks.insert("RAM".into(), own.clone());
        c.validate();
        let desk = c.lighting("Desk");
        // Main keeps its own DPI, and takes the first polling rate anyone chose.
        assert!(c.use_profile("Main"));
        c.validate();
        assert_eq!(c.mouse, vec![dpi(800), MouseAction::Polling(500)]);
        assert_eq!((c.sync_mouse, &c.gpu), (false, &own));
        assert_eq!(c.zones[1], Zone::default());
        assert!(c.device_looks.is_empty());
        assert!(c.use_profile("Desk"));
        c.validate();
        assert_eq!(c.lighting("Desk"), desk);
        // Settings the mouse can't take and doubles are dropped.
        c.mouse = vec![dpi(5), MouseAction::Debounce(4), MouseAction::Debounce(8)];
        c.validate();
        assert_eq!(c.mouse, vec![MouseAction::Debounce(8)]);
        assert!(c.profile_shows());
    }
    #[test]
    fn stepping_through_profiles() {
        let mut c = Config {
            profiles: ["Main", "Desk", "Night"]
                .map(|name| Profile {
                    name: name.into(),
                    ..Default::default()
                })
                .into(),
            ..Default::default()
        };
        c.validate();
        let mut step = |by| {
            c.step_profile(by);
            c.profile.clone()
        };
        assert_eq!([step(1), step(1), step(1)], ["Desk", "Night", "Main"]);
        assert_eq!(step(-1), "Night");
    }
    #[test]
    fn new_control_needs_consent() {
        let mut old = Config::default();
        old.validate();
        let mut new = old.clone();
        new.color = "FF0000".into();
        new.lights_off = true;
        assert!(!new.needs_consent(&old));
        new.board_rgb = true;
        assert!(new.needs_consent(&old));
        new.board_rgb = false;
        new.devices_rgb = true;
        assert!(new.needs_consent(&old));
        // The first setting ever sent to the mouse asks; after that, profiles switch freely.
        let mut desk = old.clone();
        desk.profiles.push(old.lighting("Desk"));
        desk.profile = "Desk".into();
        desk.mouse = vec![MouseAction::Polling(500)];
        desk.sync_mouse = true;
        desk.validate();
        assert!(desk.needs_consent(&old));
        let mut main = desk.clone();
        main.use_profile("Main");
        main.mouse.clear();
        assert!(!desk.needs_consent(&main));
    }
    #[test]
    fn shortcuts_are_checked() {
        let key = |mods, key| Shortcut {
            mods,
            key,
            label: "x".into(),
        };
        let mut c = Config {
            shortcuts: [
                ("lights".into(), key(3, 0x4C)),
                ("next".into(), key(4, 0x4C)), // Shift + L would swallow a capital L
                ("previous".into(), key(3, 0x4C)), // already taken
                ("format".into(), key(3, 0x46)),
            ]
            .into(),
            ..Default::default()
        };
        c.validate();
        assert_eq!(c.shortcuts.keys().collect::<Vec<_>>(), ["lights"]);
    }
    #[test]
    fn estimated_runtime() {
        // (minute, percent, on cable)
        let run = |s: &[(u64, u8, bool)]| {
            let s: Vec<_> = s
                .iter()
                .map(|&(min, percent, cable)| Sample {
                    time: min * 60,
                    device: "m".into(),
                    percent,
                    cable: Some(cable),
                })
                .collect();
            estimate(&s, "m")
        };
        // 10% in an hour at 70%: 7 hours, and a 1% wobble on the way changes nothing.
        let steady = [(0, 80, false), (30, 75, false), (60, 70, false)];
        assert_eq!(run(&steady), Some(7.0));
        let wobble = [
            (0, 80, false),
            (30, 74, false),
            (31, 75, false),
            (60, 70, false),
        ];
        assert_eq!(run(&wobble), Some(7.0));
        // A night asleep doesn't count, and neither does a recharge.
        let night = [
            (0, 80, false),
            (30, 75, false),
            (600, 75, false),
            (630, 70, false),
        ];
        assert_eq!(run(&night), Some(7.0));
        let charged = [
            (0, 80, false),
            (30, 75, false),
            (31, 75, true),
            (60, 90, true),
            (61, 90, false),
            (91, 85, false),
        ];
        assert_eq!(run(&charged), Some(8.5));
        assert_eq!(run(&steady[..2]), None); // too little data
        assert_eq!(run(&[(0, 80, false), (60, 70, true)]), None); // charging
    }
    #[test]
    fn fans_need_consent_and_sane_values() {
        let old = Config::default();
        let mut c = Config::default();
        c.fans.on = true;
        assert!(c.needs_consent(&old) && !c.needs_consent(&c.clone()));
        c.fans.speed = 255;
        c.fans.curve = vec![1, 2, 250];
        c.validate();
        assert_eq!((c.fans.speed, c.fans.curve.len()), (100, 5));
        assert!(c.fans.curve.iter().all(|s| *s <= 100));
    }
    #[test]
    fn settings_survive_a_damaged_file() {
        let dir = std::env::temp_dir().join(format!("peripheral-hub-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join("settings.json");
        let c = Config {
            brightness: 77,
            ..Default::default()
        };
        save_config(&p, &c).unwrap();
        save_config(&p, &c).unwrap(); // replaces an existing file
        assert_eq!(load_config(&p).brightness, 77);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1); // no temporary file left
        fs::write(&p, "{\"brightness\": 7").unwrap();
        assert_eq!(load_config(&p).brightness, Config::default().brightness);
        let kept = fs::read_to_string(dir.join("settings.damaged.json")).unwrap();
        assert_eq!(kept, "{\"brightness\": 7");
        fs::remove_dir_all(&dir).unwrap();
    }
}
