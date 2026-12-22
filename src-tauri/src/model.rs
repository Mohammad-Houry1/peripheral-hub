use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// A saved keyboard lighting setup. The active one mirrors Config's live values.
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
        let zones = crate::hardware::board().map_or(6, |b| b.zones.len());
        self.zones.resize_with(zones, Zone::default);
        for z in self.zones.iter_mut().chain([&mut self.gpu]) {
            if !ZONE_EFFECTS.contains(&z.effect.as_str()) {
                z.effect = "static".into();
            }
            if rgb(&z.color).is_none() {
                z.color = Zone::default().color;
            }
            z.brightness = z.brightness.min(100);
            z.speed = z.speed.min(100);
        }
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
            *p = live;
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
        true
    }
    /// Whether anything shows the active profile's lighting.
    pub fn profile_shows(&self) -> bool {
        self.keyboard_rgb
            || self.sync_mouse
            || self.board_rgb && self.zones.iter().any(|z| z.sync)
            || self.gpu_rgb && self.gpu.sync
    }
    /// The live lighting values as a profile with this name.
    pub fn lighting(&self, name: &str) -> Profile {
        Profile {
            name: name.into(),
            color: self.color.clone(),
            brightness: self.brightness,
            rgb_enabled: self.rgb_enabled,
            kb_effect: self.kb_effect.clone(),
            kb_speed: self.kb_speed,
            keys: self.keys.clone(),
        }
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
#[derive(Clone, Debug, Default, Serialize)]
pub struct Reading {
    /// Its name in hardware.json, once found.
    pub model: Option<&'static str>,
    pub present: bool,
    pub percent: Option<u8>,
    pub cable: Option<bool>,
    pub status: String,
    pub updated: u64,
    /// The maker's software that keeps the app from reading this device, if it is running.
    pub paused: Option<&'static str>,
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
        assert_eq!(c.zones, vec![Zone::default(); 6]);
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
        assert_eq!(c.zones, vec![Zone::default(); 6]);
        assert_eq!(rgb("#ff00ff"), Some([255, 0, 255]));
        assert!(rgb("🦀aa").is_none())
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
