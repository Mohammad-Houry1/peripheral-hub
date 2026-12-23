//! All device work: one thread for the lights, one for batteries and settings.
mod battery;
mod board;
mod centurion;
mod effects;
mod headset;
pub mod hid;
mod history;
mod keyboard;
mod kraken;
mod lights;
mod logitech;
mod mouse;
mod onboard;
pub mod royuan;
mod sound;
mod sound_card;
mod tune;
use crate::{
    audio::{Audio, Setting},
    gpu::{main_card, Effect, Light, Look},
    hardware::{self, Device, HEADSETS, KEYBOARDS, MICE},
    model::*,
    peripherals::{key_x, royuan, spread, Battery, Corsair, Lamp, Level, Packet, Start, ANY, OWN},
    protocol::*,
    tuning::{Change, Tuning},
};
pub use effects::{led_colors, zone_play};
use hidapi::{DeviceInfo, HidApi, HidDevice};
use std::{
    fs,
    sync::{
        mpsc::{channel, Receiver, RecvTimeoutError, Sender},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
    System::Diagnostics::ToolHelp::*,
};
use {
    battery::*, board::*, centurion::*, effects::*, headset::*, hid::*, history::*, keyboard::*,
    kraken::*, lights::*, logitech::*, mouse::*, sound::*, sound_card::*, tune::*,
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
    /// Lights of devices the app has no page for.
    pub devices: Vec<DeviceLight>,
    pub message: String,
    /// The newest recorded battery level, shown while the device isn't answering.
    pub mouse_last: Option<Sample>,
    pub headset_last: Option<Sample>,
    pub mouse_est: Option<f64>,
    pub headset_est: Option<f64>,
}
#[allow(clippy::large_enum_variant)] // a few messages a minute
#[derive(Clone)]
pub enum Command {
    Settings(Config),
    /// Sends the mouse all its settings again, in case another app changed them.
    MouseResend,
    /// Onboard profile 1-3 and the game mode bytes for it.
    KeyboardSave(u8, [u8; 5]),
    /// A setting of the headset, as its Control says.
    HeadsetSet(Setting, Vec<i16>),
    /// Reads the settings of the mouse, or of the keyboard if true, after changing some.
    Tune(bool, Option<Change>, Sender<Result<Tuning, String>>),
    Refresh,
    Exit,
}
#[allow(clippy::large_enum_variant)]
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
/// What the lighting thread is doing, for the next snapshot.
#[derive(Clone)]
struct LightStatus {
    /// None while the app isn't controlling the keyboard.
    keyboard: Option<&'static str>,
    board: String,
    gpu: String,
    /// The motherboard's lights, once it has said what it has.
    zones: Vec<String>,
    /// The graphics card, if it's a listed one.
    card: Option<&'static hardware::Card>,
}
impl Default for LightStatus {
    fn default() -> Self {
        Self {
            keyboard: None,
            board: "Starting".into(),
            gpu: "Starting".into(),
            zones: vec![],
            card: None,
        }
    }
}
/// How a motherboard's or graphics card's light is doing. `paused` and `open_app` are programs.
fn light_status(on: bool, open: bool, paused: Option<&str>, open_app: Option<&str>) -> String {
    match (paused, open_app) {
        _ if !on => "Off".into(),
        (Some(app), _) => format!("Paused: {app} is running"),
        _ if !open => "Not answering, retrying at the next scan".into(),
        (_, Some(app)) => format!("On. {app} is running: don't use its RGB page"),
        _ => "On".into(),
    }
}
/// Runs all device work until Exit. The keyboard and PC lights, other devices' lights and batteries
/// have a thread each, because one device can take seconds and would freeze the other animations.
pub fn worker(c: Config, rx: Receiver<Command>, tx: Sender<Event>) {
    let status = Arc::new(Mutex::new(LightStatus::default()));
    let rgb_status = Arc::new(Mutex::new([vec![], vec![]]));
    let started = Instant::now();
    let (monitor_tx, monitor_rx) = channel();
    let (rgb, devices): (Vec<_>, Vec<_>) = [false, true]
        .into_iter()
        .map(|slow| {
            let (rgb_tx, rgb_rx) = channel();
            let (c, status) = (c.clone(), rgb_status.clone());
            let work = move || device_lights(slow, c, rgb_rx, started, &status);
            (rgb_tx, thread::spawn(work))
        })
        .unzip();
    let battery = thread::spawn({
        let (c, tx, status) = (c.clone(), tx.clone(), status.clone());
        move || monitor(c, monitor_rx, tx, &status, &rgb_status)
    });
    lighting(c, rx, tx, monitor_tx, rgb, started, &status);
    let _ = battery.join();
    for thread in devices {
        let _ = thread.join();
    }
}
/// Drives the keyboard, motherboard and graphics card lights, and passes every other command on
/// to the battery thread. Returning closes `monitor`, which stops that thread too.
fn lighting(
    mut c: Config,
    rx: Receiver<Command>,
    tx: Sender<Event>,
    monitor: Sender<Command>,
    rgb: Vec<Sender<Command>>,
    started: Instant,
    status: &Mutex<LightStatus>,
) {
    let mut api: Option<HidApi> = None;
    let mut kb: Option<Kb> = None;
    let mut board: Option<Board> = None;
    let mut gpus: Vec<Light> = vec![];
    let mut next_scan = Instant::now();
    let mut next_proc = Instant::now();
    let mut ngenuity = false;
    let mut rgb_app = None;
    let mut processes = vec![];
    let mut pressed = [f64::NEG_INFINITY; 94];
    let mut last_frame: Option<([[u8; 3]; 94], Instant)> = None;
    let mut shown = LightStatus::default();
    let mut find_card = true;
    loop {
        let mut forward = None;
        match rx.recv_timeout(match &kb {
            _ if board.is_some() && c.zones.iter().any(|z| zone_moves(&c, z)) => {
                Duration::from_millis(50)
            }
            _ if !gpus.is_empty() && zone_moves(&c, &c.gpu) => Duration::from_millis(50),
            Some(_) if animated(&c.kb_effect) && !c.lights_off => Duration::from_millis(50),
            Some(_) => Duration::from_millis(KEEPALIVE_MS),
            None => Duration::from_millis(750),
        }) {
            Ok(Command::Exit) | Err(RecvTimeoutError::Disconnected) => return,
            // Saved here, so live frames never land in the middle of it.
            Ok(Command::KeyboardSave(profile, game)) => {
                let result = match refreshed(&mut api) {
                    Some(a) => keyboard_save(a, &c, profile, game),
                    None => Err("HID unavailable".into()),
                };
                let _ = tx.send(Event::Reply("Keyboard profile", result));
                last_frame = None;
            }
            Ok(command) => {
                if let Command::Settings(new) = &command {
                    c = new.clone();
                    next_proc = Instant::now();
                }
                if matches!(command, Command::Settings(_) | Command::Refresh) {
                    for lights in &rgb {
                        let _ = lights.send(command.clone());
                    }
                    next_scan = Instant::now();
                }
                find_card |= matches!(command, Command::Refresh);
                forward = Some(command);
            }
            Err(RecvTimeoutError::Timeout) => {}
        }
        let t = Instant::now();
        // Dark keys need the app too: without it the keyboard shows its saved profile.
        let keyboard_on = c.keyboard_rgb || c.lights_off;
        if t >= next_proc && (keyboard_on || c.board_rgb || c.gpu_rgb) {
            processes = process_names();
            ngenuity = processes
                .iter()
                .any(|s| s.contains("ngenuity") || s.contains("openrgb"));
            rgb_app = hid::rgb_app(&processes);
            next_proc = t + Duration::from_secs(5);
        }
        if ngenuity || !keyboard_on {
            kb = None;
            shown.keyboard = None;
        }
        // The last colors stay on until something else sets them or the PC restarts.
        if rgb_app.is_some() || !c.board_rgb {
            board = None;
        }
        // Asking the driver could keep a laptop's graphics card awake, so not on every scan.
        if t >= next_scan && std::mem::take(&mut find_card) && shown.card.is_none() {
            shown.card = Light::detect();
        }
        let card_app = rgb_app.or_else(|| maker_app(&shown.card?.brand, &processes));
        if card_app.is_some() || !c.gpu_rgb {
            gpus.clear();
        }
        if t >= next_scan {
            // ponytail: one of two cards that stops answering waits for the other or a restart
            if c.gpu_rgb && card_app.is_none() && gpus.is_empty() {
                gpus = Light::open();
                // Cards can share their IDs, and only one of the names has the chip that answered.
                shown.card = main_card(gpus.iter().map(|g| g.card)).or(shown.card);
            }
            // Listing devices is slow enough to show in an animation, so only do it when needed.
            let find_kb = keyboard_on && !ngenuity && kb.is_none();
            let find_board = c.board_rgb && rgb_app.is_none() && board.is_none();
            if find_kb || find_board {
                if let Some(a) = refreshed(&mut api) {
                    if find_kb {
                        kb = Kb::open(a);
                        if kb.is_none() {
                            shown.keyboard = Some("RGB collection unavailable");
                        }
                    }
                    if find_board {
                        board = Board::open(a);
                        if let Some(b) = &board {
                            shown.zones = b.names.clone();
                        }
                    }
                }
            }
            next_scan = t + Duration::from_secs(c.interval);
        }
        if let Some(d) = kb.as_ref() {
            let secs = started.elapsed().as_secs_f64();
            if reactive(&c.kb_effect) && !c.lights_off {
                poll_keys(&mut pressed, secs)
            }
            let frame = keyboard_colors(&c, secs, &pressed);
            // Unchanged frames are only resent as a keepalive, not 20 times a second.
            let due = last_frame.as_ref().is_none_or(|(f, at)| {
                *f != frame || at.elapsed() >= Duration::from_millis(KEEPALIVE_MS - 50)
            });
            if !due {
            } else if keyboard_send(d, &frame) {
                last_frame = Some((frame, Instant::now()));
                shown.keyboard = Some("Live RGB active")
            } else {
                kb = None;
                // The next scan opens the keyboard again, e.g. after a replug or sleep.
                shown.keyboard = Some("RGB write failed • retrying at the next scan")
            }
        }
        if let Some(b) = board.as_mut() {
            // On failure the next scan opens it again.
            if !b.show(zone_colors(&c, started.elapsed().as_secs_f64())) {
                board = None;
            }
        }
        if !gpus.is_empty() {
            let color = zone_color(&c, &c.gpu, started.elapsed().as_secs_f64());
            let look = zone_play(&c, &c.gpu);
            gpus.retain_mut(|g| g.show(color, look));
        }
        let center = |brand: Option<&String>| control_center(brand?, &processes);
        let maker = hardware::boards().first().map(|b| &b.brand);
        shown.board = light_status(c.board_rgb, board.is_some(), rgb_app, center(maker));
        let maker = shown.card.map(|c| &c.brand);
        shown.gpu = light_status(c.gpu_rgb, !gpus.is_empty(), card_app, center(maker));
        *status.lock().unwrap_or_else(|e| e.into_inner()) = shown.clone();
        // Passed on last, so the snapshot it causes already has the new light status.
        if let Some(command) = forward {
            if monitor.send(command).is_err() {
                let stopped = "Battery monitoring stopped working. Restart the app.";
                let _ = tx.send(Event::Reply("Peripheral Hub", Err(stopped.into())));
            }
        }
    }
}
/// Reads batteries, writes mouse and headset settings, and sends the snapshots and alerts.
fn monitor(
    mut c: Config,
    rx: Receiver<Command>,
    tx: Sender<Event>,
    lights: &Mutex<LightStatus>,
    devices: &Mutex<[Vec<DeviceLight>; 2]>,
) {
    let root = root();
    let data = root.join("battery-history.json");
    let mut history: Vec<Sample> = fs::read(&data)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    history.truncate(10080);
    let mut snapshot = Snapshot {
        mouse_last: last_known(&history, "mouse"),
        headset_last: last_known(&history, "headset"),
        ..Default::default()
    };
    let mut api = HidApi::new().ok();
    let mut hs: Option<Headset> = None;
    let mut listener = Listener::default();
    // What the mouse already has, so a restart doesn't send it all again.
    let sent = root.join("mouse.json");
    let mut sync = MouseSync {
        sent: fs::read(&sent)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default(),
        ..Default::default()
    };
    let heard_file = root.join("headset.json");
    let mut heard: Heard = fs::read(&heard_file)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let kept_file = root.join("tuning.json");
    let mut kept: Kept = fs::read(&kept_file)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    let save_sent = |list: &[MouseAction]| {
        let _ = write_atomic(&sent, &serde_json::to_vec(list).unwrap_or_default());
    };
    let (mut keyboard_here, mut board_here) = (false, false);
    // What was found on this PC. Kept when it's unplugged, so its alerts still have a name.
    let mut mouse: Option<Model> = None;
    let mut headset: Option<Model> = None;
    let mut keyboard: Option<Model> = None;

    let mut gate_m = AlertGate::default();
    let mut gate_h = AlertGate::default();
    let mut gate_k = AlertGate::default();
    let mut next_scan = Instant::now();
    let mut next_head = Instant::now() + Duration::from_secs(15);
    let mut next_proc = Instant::now();
    let mut next_publish = Instant::now();
    let mut core = false;
    let mut razer = false;
    let mut processes = vec![];
    let mut last_sample = history.last().map(|s| s.time);
    let mut last_active_query = c.headset_queries;
    loop {
        match rx.recv_timeout(Duration::from_millis(750)) {
            Ok(Command::Exit) | Err(RecvTimeoutError::Disconnected) => break,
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
            Ok(Command::HeadsetSet(s, value)) => {
                let result = match (hs.as_mut(), &api, &headset) {
                    (Some(h), ..) if !razer => h.set(s, &value),
                    (_, Some(a), Some(shown)) => set_headset(a, &processes, shown, s, &value),
                    _ => Err("The headset isn't available.".into()),
                };
                if let (Ok(()), Some(shown)) = (&result, &headset) {
                    for (s, value) in now_set(&snapshot.headset.controls, s, value) {
                        heard.remember(&shown.name, s, &value);
                        let mut controls = snapshot.headset.controls.iter_mut();
                        if let Some(c) = controls.find(|c| c.id == s) {
                            c.value = value;
                        }
                    }
                    let file = serde_json::to_vec(&heard).unwrap_or_default();
                    let _ = write_atomic(&heard_file, &file);
                }
                // Sent before the result, so the page has the new value by then.
                snapshot.headset.model = headset.clone();
                let _ = tx.send(Event::Snapshot(snapshot.clone()));
                let result = result.map(|()| "Sent to the headset.".into());
                reply(&tx, &mut snapshot, "Headset settings", result);
            }
            Ok(Command::Tune(keys, change, answer)) => {
                let shown = if keys { &keyboard } else { &mouse };
                let result = match (refreshed(&mut api), shown) {
                    (Some(a), Some(m)) => tune(a, &processes, m, change.as_ref(), &mut kept),
                    _ => Err("It isn't available.".into()),
                };
                if change.is_some() {
                    let file = serde_json::to_vec(&kept).unwrap_or_default();
                    let _ = write_atomic(&kept_file, &file);
                }
                let _ = answer.send(result);
            }
            Ok(command @ (Command::Settings(_) | Command::MouseResend)) => {
                match command {
                    Command::Settings(new) => c = new,
                    _ => sync = MouseSync::default(),
                }
                if let Some(result) = sync.changed(&c, |a| run_mouse(&mut api, a)) {
                    save_sent(&sync.sent);
                    let result =
                        result.map_err(|e| format!("{e} The app tries again when it answers."));
                    reply(&tx, &mut snapshot, "Mouse settings", result);
                }
                next_publish = Instant::now();
                next_scan = Instant::now();
                next_proc = Instant::now();
                if c.headset_queries && !last_active_query {
                    next_head = Instant::now() + Duration::from_secs(15)
                }
                last_active_query = c.headset_queries;
            }
            // Keyboard saves are done by the lighting thread.
            Ok(Command::KeyboardSave(..)) | Err(RecvTimeoutError::Timeout) => {}
        }
        let t = Instant::now();
        if t >= next_proc {
            processes = process_names();
            core = processes
                .iter()
                .any(|s| s.contains("glorious") || s == "core.exe");
            razer = processes
                .iter()
                .any(|s| s.contains("razer") || s.contains("synapse"));
            next_proc = t + Duration::from_secs(5);
        }
        if t >= next_scan {
            if api.is_none() {
                api = HidApi::new().ok()
            }
            if let Some(a) = api.as_mut() {
                if a.refresh_devices().is_ok() {
                    snapshot.message = "Hardware scan completed".into();
                    snapshot.mouse = mouse_read(a, core);
                    let awake = snapshot.mouse.percent.is_some();
                    if let Some(result) = sync.retry(&c, awake, |actions| mouse_write(a, actions)) {
                        save_sent(&sync.sent);
                        reply(&tx, &mut snapshot, "Mouse settings", result);
                    }
                    let mut found = hardware::plugged(&MICE, true, a).map(Device::model);
                    let mut others = if logitech_count(a) > 0 {
                        logitech_batteries(a)
                    } else {
                        vec![]
                    };
                    let mut other = |list, kind| {
                        battery_read(list, a, &processes).or_else(|| {
                            let i = others.iter().position(|d| d.0 == kind)?;
                            let (_, model, reading) = others.remove(i);
                            Some((model, reading))
                        })
                    };
                    if found.is_none() {
                        if let Some((model, reading)) = other(&MICE, Kind::Mouse) {
                            found = Some(model);
                            snapshot.mouse = reading;
                        }
                    }
                    mouse = found.or(mouse);
                    let found = hardware::plugged(&KEYBOARDS, true, a)
                        .or_else(|| hardware::plugged(&KEYBOARDS, false, a))
                        .map(Device::model);
                    keyboard_here = found.is_some();
                    keyboard = found.or(keyboard);
                    board_here = board_chip(a).is_some();

                    let own = hardware::plugged(&HEADSETS, true, a);
                    let gone = own.is_none();
                    headset = own.map(Device::model).or(headset);
                    if gone {
                        hs = None;
                        snapshot.headset = status(false, "USB receiver not detected");
                        if let Some((model, reading)) = other(&HEADSETS, Kind::Headset) {
                            snapshot.headset = reading;
                            heard.fill(&model.name, &mut snapshot.headset.controls);
                            headset = Some(model);
                        }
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
                    listener.follow(a);
                    if let Some(d) = own {
                        snapshot.headset.controls = controls(d);
                        heard.fill(&d.name, &mut snapshot.headset.controls);
                    }
                } else {
                    snapshot.message = "HID refresh failed".into()
                }
            } else {
                snapshot.message = "HID initialization failed".into()
            }
            next_scan = t + Duration::from_secs(c.interval);
        }
        listener.listen();
        listener.fill(headset.as_ref(), &mut snapshot.headset);
        if let Some(h) = hs.as_mut() {
            if !h.passive() {
                hs = None;
                snapshot.headset = status(true, "HID reader unavailable");
            } else {
                if c.headset_queries && !razer && t >= next_head {
                    h.query();
                    next_head = t + Duration::from_secs(180);
                }
                snapshot.headset = Reading {
                    controls: h.controls.clone(),
                    ..h.reading.clone()
                };
                if let Some(shown) = &headset {
                    heard.fill(&shown.name, &mut snapshot.headset.controls);
                }
                if snapshot.headset.updated > 0
                    && now().saturating_sub(snapshot.headset.updated) > 600
                {
                    snapshot.headset.percent = None;
                    snapshot.headset.status = "Last battery report is stale".into()
                }
            }
        }
        if t >= next_publish {
            let light = lights.lock().unwrap_or_else(|e| e.into_inner()).clone();
            snapshot.keyboard = status(
                keyboard_here,
                match &keyboard {
                    _ if !keyboard_here => "USB interface not detected",
                    Some(k) if !k.full => "Connected",
                    _ => light.keyboard.unwrap_or("Wired USB • no battery"),
                },
            );
            snapshot.board = status(
                board_here,
                if board_here {
                    &light.board
                } else {
                    "Not detected"
                },
            );
            snapshot.gpu = status(
                light.card.is_some(),
                if light.card.is_some() {
                    &light.gpu
                } else {
                    "Not detected"
                },
            );
            snapshot.devices = devices.lock().unwrap_or_else(|e| e.into_inner()).concat();
            snapshot.mouse.model = mouse.clone();
            snapshot.headset.model = headset.clone();
            snapshot.keyboard.model = keyboard.clone();
            snapshot.board.model = hardware::boards().first().map(|b| Model {
                brand: b.brand.clone(),
                name: b.name.clone(),
                zones: if light.zones.is_empty() {
                    b.zones.iter().map(|z| z.0.clone()).collect()
                } else {
                    light.zones
                },
                ..Default::default()
            });
            snapshot.gpu.model = light.card.map(|c| Model {
                brand: c.brand.clone(),
                name: c.name.clone(),
                effects: c.chip.effects(),
                ..Default::default()
            });
            let title = |m: &Model| format!("{} {}", m.brand, m.name);
            for (title, reading, gate) in [
                (mouse.as_ref().map(title), &snapshot.mouse, &mut gate_m),
                (headset.as_ref().map(title), &snapshot.headset, &mut gate_h),
                (
                    keyboard.as_ref().map(title),
                    &snapshot.keyboard,
                    &mut gate_k,
                ),
            ] {
                for (kind, msg) in gate.update(reading, &c) {
                    let title = title.clone().unwrap_or("Peripheral Hub".into());
                    let _ = tx.send(Event::Alert(kind, title, msg));
                }
            }
            append(&mut history, "mouse", &snapshot.mouse);
            append(&mut history, "headset", &snapshot.headset);
            if last_sample != history.last().map(|s| s.time) {
                persist_history(&data, &history);
                last_sample = history.last().map(|s| s.time);
            }
            keep_level(&mut snapshot.mouse_last, "mouse", &snapshot.mouse);
            keep_level(&mut snapshot.headset_last, "headset", &snapshot.headset);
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
mod worker_tests {
    use super::*;
    #[test]
    fn mouse_gets_what_the_profile_asks_for() {
        let off = Config {
            mouse: vec![MouseAction::Polling(500)],
            ..Default::default()
        };
        let on = Config {
            sync_mouse: true,
            ..off.clone()
        };
        let red = Config {
            color: "FF0000".into(),
            ..on.clone()
        };
        let sent = || Ok("Sent.".to_string());
        let asleep = || Err("Asleep.".to_string());
        let mut s = MouseSync::default();
        assert_eq!(
            s.changed(&off, |a| {
                assert_eq!(a, off.mouse);
                sent()
            }),
            Some(sent())
        );
        // Only what changed is sent.
        let look = |c: &Config| [mouse_sync_action(c)];
        assert_eq!(
            s.changed(&on, |a| {
                assert_eq!(a, look(&on));
                sent()
            }),
            Some(sent())
        );
        assert_eq!(s.changed(&on, |_| panic!("it has this")), None);
        assert_eq!(s.retry(&on, true, |_| panic!("nothing to retry")), None);
        // The mouse sleeps through a color change, which is reported once.
        assert!(s.changed(&red, |_| asleep()).unwrap().is_err());
        assert_eq!(s.changed(&red, |_| panic!("already reported")), None);
        assert_eq!(s.retry(&red, false, |_| panic!("still asleep")), None);
        assert_eq!(s.retry(&red, true, |_| asleep()), None);
        assert_eq!(
            s.retry(&red, true, |a| {
                assert_eq!(a, look(&red));
                sent()
            }),
            Some(sent())
        );
        assert_eq!(s.retry(&red, true, |_| panic!("already sent")), None);
        // A failed transfer may have half arrived, so going back sends the old value again.
        assert!(s.changed(&on, |_| asleep()).unwrap().is_err());
        assert_eq!(s.changed(&red, |_| sent()), Some(sent()));
        // Turning sync off drops a waiting retry.
        assert!(s.changed(&on, |_| asleep()).unwrap().is_err());
        assert_eq!(s.changed(&off, |_| panic!("sync is off")), None);
        assert_eq!(s.retry(&off, true, |_| panic!("sync is off")), None);
    }
    /// Battery work can block for seconds; lighting must not wait for it. Every light is off in
    /// this config, so no device is opened.
    #[test]
    fn lighting_runs_while_battery_work_is_stuck() {
        let (tx, rx) = channel();
        let (events, _keep) = channel();
        let (monitor, stuck) = channel(); // nobody reads it until the end
        let status = Mutex::new(LightStatus::default());
        for c in [
            Command::MouseResend,
            Command::Settings(Config::default()),
            Command::Refresh,
            Command::Exit,
        ] {
            tx.send(c).unwrap();
        }
        lighting(
            Config::default(),
            rx,
            events,
            monitor,
            vec![],
            Instant::now(),
            &status,
        );
        assert!(matches!(stuck.recv(), Ok(Command::MouseResend)));
        assert!(matches!(stuck.recv(), Ok(Command::Settings(_))));
        assert!(matches!(stuck.recv(), Ok(Command::Refresh)));
        assert!(stuck.recv().is_err()); // closed, which tells the battery thread to stop
        assert_eq!(status.lock().unwrap().board, "Off");
    }
    #[test]
    fn stopped_battery_work_is_reported() {
        let (tx, rx) = channel();
        let (events, results) = channel();
        let (monitor, gone) = channel();
        drop(gone);
        tx.send(Command::Refresh).unwrap();
        tx.send(Command::Exit).unwrap();
        lighting(
            Config::default(),
            rx,
            events,
            monitor,
            vec![],
            Instant::now(),
            &Mutex::default(),
        );
        assert!(matches!(results.recv(), Ok(Event::Reply(_, Err(_)))));
    }
    #[test]
    fn last_known_follows_every_reading() {
        let mut last = None;
        let mut r = Reading {
            percent: Some(80),
            updated: 100,
            ..Default::default()
        };
        keep_level(&mut last, "mouse", &r);
        r.updated = 640; // unchanged, so the history skips it
        keep_level(&mut last, "mouse", &r);
        keep_level(&mut last, "mouse", &Reading::default()); // asleep
        assert_eq!(last.map(|s| (s.time, s.percent)), Some((640, 80)));
    }
    #[test]
    fn last_known_battery() {
        let at = |device: &str, time, percent| Sample {
            time,
            device: device.into(),
            percent,
            cable: None,
        };
        let h = [at("mouse", 1, 70), at("mouse", 2, 67), at("headset", 3, 49)];
        assert_eq!(
            last_known(&h, "mouse").map(|s| (s.time, s.percent)),
            Some((2, 67))
        );
        assert!(last_known(&h[..2], "headset").is_none());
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
        let colors = vec![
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
    fn what_a_light_says() {
        let (pause, gcc) = (Some("Zotac FireStorm"), Some("Gigabyte Control Center"));
        assert_eq!(light_status(false, false, pause, gcc), "Off");
        assert_eq!(
            light_status(true, true, pause, None),
            "Paused: Zotac FireStorm is running"
        );
        assert_eq!(
            light_status(true, false, None, gcc),
            "Not answering, retrying at the next scan"
        );
        assert_eq!(
            light_status(true, true, None, gcc),
            "On. Gigabyte Control Center is running: don't use its RGB page"
        );
        assert_eq!(light_status(true, true, None, None), "On");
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
        assert_eq!(zone_colors(&c, 0.0), [[255, 0, 0]; ZONES]);
        assert!(!zone_moves(&c, &c.gpu));
        assert_eq!(zone_color(&c, &c.gpu, 0.0), [255, 0, 0]);
        // A card that plays its light by itself gets the same look, without what doesn't show.
        let play = |effect: &str, brightness| {
            let gpu = Zone {
                sync: false,
                effect: effect.into(),
                color: "FF0000".into(),
                brightness,
                speed: 40,
            };
            zone_play(&c, &gpu)
        };
        let look = |effect, color, brightness, speed| Look {
            effect,
            color,
            brightness,
            speed,
        };
        assert_eq!(play("static", 50), look(Effect::Solid, [127, 0, 0], 0, 0));
        assert_eq!(
            play("breathing", 100),
            look(Effect::Breathing, [255, 0, 0], 0, 40)
        );
        assert_eq!(play("sun", 50), look(Effect::Cycle, [0; 3], 50, 40));
        assert_eq!(play("off", 50), look(Effect::Solid, [0; 3], 0, 0));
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
    fn lights_off_covers_everything() {
        let own = Zone {
            sync: false,
            ..Default::default()
        };
        let mut c = Config {
            kb_effect: "wave".into(),
            gpu: own.clone(),
            ..Default::default()
        };
        c.validate();
        let light = MouseAction::Lighting {
            effect: 4,
            colors: vec![[255, 0, 0]],
            rate: 50,
            brightness: 50,
            wireless: None,
        };
        c.mouse = vec![light.clone(), MouseAction::Polling(500)];
        assert!(mouse_wanted(&c).contains(&light));
        c.lights_off = true;
        let idle = [f64::NEG_INFINITY; 94];
        assert_eq!(keyboard_colors(&c, 1.0, &idle), [[0; 3]; 94]);
        // What gets saved to the keyboard is the profile's look, not the darkness.
        assert_ne!(saved_frames(&c).unwrap()[0], [[0; 3]; 94]);
        assert_eq!(zone_colors(&c, 1.0), [[0; 3]; ZONES]);
        assert_eq!(zone_color(&c, &c.gpu, 1.0), [0; 3]);
        c.gpu.effect = "spectrum".into();
        let play = zone_play(&c, &c.gpu);
        assert_eq!((play.effect, play.color), (Effect::Solid, [0; 3]));
        assert_eq!(led_colors(&c, &own, 1.0, &[0.0, 0.5, 1.0]), [[0; 3]; 3]);
        assert!(!zone_moves(&c, &c.zones[0]));
        let dark = |c: &Config| {
            let mut list = mouse_wanted(c).into_iter();
            list.any(|a| matches!(a, MouseAction::Lighting { effect: 0, .. }))
        };
        assert!(dark(&c) && mouse_wanted(&c).contains(&MouseAction::Polling(500)));
        // A mouse whose light was never set here couldn't get it back, so it stays as it is.
        c.mouse.remove(0);
        assert!(!dark(&c));
        c.sync_mouse = true;
        assert!(dark(&c));
    }
    #[test]
    fn effects_run_along_a_strip() {
        let mut c = Config {
            color: "FF0000".into(),
            brightness: 100,
            kb_effect: "wave".into(),
            ..Default::default()
        };
        let synced = Zone::default();
        let wave = led_colors(&c, &synced, 0.0, &spread(60));
        assert_eq!(wave.len(), 60);
        assert_ne!(wave[0], wave[30]);
        assert_ne!(wave[0], wave[1]); // no blocks of one color
        assert_eq!(led_colors(&c, &synced, 0.0, &spread(1)).len(), 1);
        assert!(led_colors(&c, &synced, 0.0, &[]).is_empty());
        // Painted keys and key presses mean nothing on a strip: it shows the main color.
        for effect in ["perkey", "flame"] {
            c.kb_effect = effect.into();
            assert_eq!(led_colors(&c, &synced, 0.0, &spread(2)), [[255, 0, 0]; 2]);
        }
        let blue = Zone {
            sync: false,
            color: "0000FF".into(),
            ..Default::default()
        };
        assert_eq!(led_colors(&c, &blue, 0.0, &spread(2)), [[0, 0, 255]; 2]);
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
