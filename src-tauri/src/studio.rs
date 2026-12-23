use crate::{
    audio::Setting,
    devices::{self, Command, Event, Snapshot},
    gpu,
    model::{self, Config, Sample},
    ram,
    shortcuts::Shortcuts,
    tuning::{Change, Tuning},
};
use serde::Serialize;
use std::{
    fs,
    io::Write,
    sync::{mpsc, Arc, Mutex},
    thread,
    time::Duration,
};
use tauri::{
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder,
};

const ICON: &[u8] = include_bytes!("../icons/icon.png");

#[derive(Clone, Serialize)]
struct Notice {
    time: u64,
    title: String,
    body: String,
    /// "battery", "device", "warning" or "info".
    kind: String,
}
/// How a command turned out, for the open dashboard.
#[derive(Clone, Serialize)]
struct Outcome {
    /// Which command this answers, e.g. "Mouse settings".
    title: &'static str,
    text: String,
    error: bool,
}
#[derive(Clone, Serialize)]
struct Dashboard {
    config: Config,
    snapshot: Snapshot,
    notices: Vec<Notice>,
}
struct Hub {
    data: Arc<Mutex<Dashboard>>,
    tx: mpsc::Sender<Command>,
    shortcuts: Shortcuts,
    worker: Mutex<Option<thread::JoinHandle<()>>>,
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
/// Sets (Some) or deletes (None) a string value under HKCU, creating the key if needed.
fn reg_set(path: &str, name: &str, value: Option<&str>) -> Result<(), String> {
    use windows_sys::Win32::System::Registry::*;
    unsafe {
        let mut key = std::ptr::null_mut();
        let p = wide(path);
        let err = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            p.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut key,
            std::ptr::null_mut(),
        );
        if err != 0 {
            return Err(format!("registry error {err}"));
        }
        let n = wide(name);
        let err = match value {
            Some(v) => {
                let v = wide(v);
                RegSetValueExW(
                    key,
                    n.as_ptr(),
                    0,
                    REG_SZ,
                    v.as_ptr() as *const u8,
                    (v.len() * 2) as u32,
                )
            }
            None => RegDeleteValueW(key, n.as_ptr()),
        };
        RegCloseKey(key);
        if err == 0 || value.is_none() && err == 2 {
            Ok(())
        } else {
            Err(format!("registry error {err}"))
        }
    }
}
fn autostart(enable: bool) -> Result<(), String> {
    let cmd = if enable {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        Some(format!("\"{}\" --tray", exe.display()))
    } else {
        None
    };
    reg_set(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
        "PeripheralHub",
        cmd.as_deref(),
    )
    .map_err(|e| format!("Startup {e}"))
}
/// Registers our AppUserModelID so toasts show "Peripheral Hub" and our icon instead of
/// "Windows PowerShell" (what Tauri's notification plugin used for any build run from target\).
// ponytail: the key outlives an uninstall; add NSIS uninstall cleanup if that matters.
fn register_toast_identity(app: &AppHandle) {
    let icon = model::root().join("toast-icon.png");
    let _ = fs::write(&icon, ICON);
    let key = format!(
        "Software\\Classes\\AppUserModelId\\{}",
        app.config().identifier
    );
    let _ = reg_set(&key, "DisplayName", Some("Peripheral Hub"));
    let _ = reg_set(&key, "IconUri", Some(&icon.display().to_string()));
}
/// Logs a notice for the Activity page and, if `toast` is set, also shows it in Windows.
fn push_notice(
    app: &AppHandle,
    data: &Arc<Mutex<Dashboard>>,
    kind: &str,
    title: String,
    body: String,
    toast: bool,
) {
    let notice = Notice {
        time: model::now(),
        title,
        body,
        kind: kind.into(),
    };
    if let Ok(mut d) = data.lock() {
        d.notices.insert(0, notice.clone());
        d.notices.truncate(100);
    }
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(model::root().join("notifications.log"))
    {
        let _ = writeln!(
            f,
            "{} | {} | {} | {}",
            notice.time, notice.title, notice.body, notice.kind
        );
    }
    let _ = app.emit("hub-changed", ());
    if !toast {
        return;
    }
    let _ = tauri_winrt_notification::Toast::new(&app.config().identifier)
        .title(&notice.title)
        .text1(&notice.body)
        .on_activated({
            let app = app.clone();
            move |_| {
                let _ = open_window(&app);
                Ok(())
            }
        })
        .show();
}
fn muted(data: &Mutex<Dashboard>) -> bool {
    data.lock().is_ok_and(|d| d.config.quiet)
}
fn dashboard_open(app: &AppHandle) -> bool {
    app.get_webview_window("main")
        .is_some_and(|w| !w.is_minimized().unwrap_or(false))
}
#[tauri::command]
fn dashboard(hub: State<'_, Hub>) -> Result<Dashboard, String> {
    hub.data
        .lock()
        .map(|x| x.clone())
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn save_settings(app: AppHandle, config: Config, confirmed: bool) -> Result<Config, String> {
    apply_config(&app, config, confirmed)
}
/// Saves the settings and hands them to the worker, the tray menu and the open dashboard.
fn apply_config(app: &AppHandle, mut config: Config, confirmed: bool) -> Result<Config, String> {
    let hub = app.state::<Hub>();
    config.validate();
    let mut d = hub.data.lock().map_err(|e| e.to_string())?;
    if !confirmed && config.needs_consent(&d.config) {
        return Err("Confirm the experimental controls before enabling them.".into());
    }
    if config.startup != d.config.startup || config.startup {
        autostart(config.startup)?
    }
    model::save_config(&model::root().join("settings.json"), &config).map_err(|e| e.to_string())?;
    hub.tx
        .send(Command::Settings(config.clone()))
        .map_err(|e| e.to_string())?;
    hub.shortcuts.set(&config.shortcuts);
    d.config = config.clone();
    // The tray menu is built on the main thread, which may be waiting for this lock.
    drop(d);
    if let (Some(tray), Ok(menu)) = (app.tray_by_id("hub-tray"), tray_menu(app, &config)) {
        let _ = tray.set_menu(Some(menu));
    }
    let _ = app.emit("hub-changed", ());
    Ok(config)
}
#[tauri::command]
fn refresh_devices(hub: State<'_, Hub>) -> Result<(), String> {
    hub.tx.send(Command::Refresh).map_err(|e| e.to_string())
}
#[tauri::command]
fn resend_mouse(hub: State<'_, Hub>) -> Result<(), String> {
    hub.tx.send(Command::MouseResend).map_err(|e| e.to_string())
}
#[tauri::command]
fn set_headset(
    hub: State<'_, Hub>,
    setting: Setting,
    value: Vec<i16>,
    confirmed: bool,
) -> Result<(), String> {
    if !confirmed {
        return Err("Explicit confirmation required".into());
    }
    hub.tx
        .send(Command::HeadsetSet(setting, value))
        .map_err(|e| e.to_string())
}
/// What is set on the mouse or keyboard, after changing some of it. Off the main thread, because the
/// device takes a moment to answer.
#[tauri::command(async)]
fn tune(
    hub: State<'_, Hub>,
    keyboard: bool,
    change: Option<Change>,
    confirmed: bool,
) -> Result<Tuning, String> {
    if change.is_some() && !confirmed {
        return Err("Explicit confirmation required".into());
    }
    let (tx, rx) = mpsc::channel();
    hub.tx
        .send(Command::Tune(keyboard, change, tx))
        .map_err(|e| e.to_string())?;
    rx.recv_timeout(Duration::from_secs(30))
        .map_err(|_| "It took too long to answer.".to_string())?
}
#[tauri::command]
fn save_keyboard(
    hub: State<'_, Hub>,
    profile: u8,
    game_mode: bool,
    block_alt_tab: bool,
    confirmed: bool,
) -> Result<(), String> {
    if !confirmed {
        return Err("Explicit confirmation required".into());
    }
    if !(1..=3).contains(&profile) {
        return Err("Profile must be 1, 2 or 3".into());
    }
    let game = [block_alt_tab as u8, 0, 0, 0, game_mode as u8];
    hub.tx
        .send(Command::KeyboardSave(profile, game))
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn battery_history() -> Vec<Sample> {
    let mut history: Vec<Sample> = fs::read(model::root().join("battery-history.json"))
        .ok()
        .and_then(|x| serde_json::from_slice(&x).ok())
        .unwrap_or_default();
    if history.len() > 10080 {
        history.drain(..history.len() - 10080);
    }
    history
}
/// Off the main thread, because it looks through every USB device.
#[tauri::command(async)]
fn hardware_report(hub: State<'_, Hub>) -> String {
    let now = hub.data.lock().unwrap_or_else(|e| e.into_inner());
    let snapshot = now.snapshot.clone();
    drop(now);
    crate::report::text(&snapshot)
}
/// The graphics cards' fans, and whether the app controls them now.
#[tauri::command(async)]
fn fans() -> serde_json::Value {
    serde_json::json!({ "cards": gpu::fans::read(), "running": gpu::fans::running() })
}
/// Starts controlling them, which has to be turned on in the settings first. Windows asks too.
#[tauri::command(async)]
fn start_fans(hub: State<'_, Hub>) -> Result<(), String> {
    if !hub.data.lock().map_err(|e| e.to_string())?.config.fans.on {
        return Err("Turn on fan control first.".into());
    }
    gpu::fans::start(&model::root().join("settings.json"))
}
/// The memory whose lights the app may control, if this PC has some, and how that's going.
#[tauri::command(async)]
fn memory() -> Option<ram::Memory> {
    ram::state()
}
/// Starts controlling them, like the fans.
#[tauri::command(async)]
fn start_memory(hub: State<'_, Hub>) -> Result<(), String> {
    if !hub.data.lock().map_err(|e| e.to_string())?.config.ram_rgb {
        return Err("Turn on the memory's lights first.".into());
    }
    ram::start(&model::root().join("settings.json"))
}
#[tauri::command]
fn test_notification(app: AppHandle, hub: State<'_, Hub>) {
    push_notice(
        &app,
        &hub.data,
        "info",
        "Testing, testing".into(),
        "If you can read this, alerts are working.".into(),
        true,
    );
}
/// Opens one of a few fixed pages, so the dashboard can't open anything else.
#[tauri::command]
fn open_page(page: &str) -> Result<(), String> {
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let address = match page {
        "sound" => "ms-settings:sound",
        "pawnio" => "https://pawnio.eu/",
        "download" => "https://github.com/Mohammad-Houry1/peripheral-hub/releases/latest",
        "supported" => {
            "https://github.com/Mohammad-Houry1/peripheral-hub/blob/main/docs/supported/README.md"
        }
        _ => return Err("Unknown page".into()),
    };
    let h = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            wide("open").as_ptr(),
            wide(address).as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if h as usize <= 32 {
        return Err(format!("Couldn't open {address}"));
    }
    Ok(())
}
/// Asks where to save a backup. None if cancelled.
fn pick_backup_path() -> Option<String> {
    use windows_sys::Win32::UI::{Controls::Dialogs::*, WindowsAndMessaging::GetForegroundWindow};
    let mut path = wide("peripheral-hub-backup.json");
    path.resize(1024, 0);
    let filter = wide("Backup (*.json)\0*.json\0");
    let (title, extension) = (wide("Save a backup"), wide("json"));
    unsafe {
        let mut o: OPENFILENAMEW = std::mem::zeroed();
        o.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        o.hwndOwner = GetForegroundWindow();
        o.lpstrFilter = filter.as_ptr();
        o.lpstrFile = path.as_mut_ptr();
        o.nMaxFile = path.len() as u32;
        o.lpstrTitle = title.as_ptr();
        o.lpstrDefExt = extension.as_ptr();
        o.Flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_HIDEREADONLY;
        if GetSaveFileNameW(&mut o) == 0 {
            return None;
        }
    }
    let end = path.iter().position(|c| *c == 0)?;
    Some(String::from_utf16_lossy(&path[..end]))
}
/// Saves all settings and profiles to a file the user picks. False if they cancel.
#[tauri::command(async)]
fn save_backup(app: AppHandle, hub: State<'_, Hub>) -> Result<bool, String> {
    let config = hub.data.lock().map_err(|e| e.to_string())?.config.clone();
    let backup = serde_json::json!({
        "app": "Peripheral Hub",
        "version": app.package_info().version.to_string(),
        "settings": config,
    });
    // The dialog wants a thread of its own that nothing else has set up.
    let path = thread::spawn(pick_backup_path).join();
    let Some(path) = path.map_err(|_| "The save window failed")? else {
        return Ok(false);
    };
    let text = serde_json::to_vec_pretty(&backup).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| e.to_string())?;
    Ok(true)
}
#[tauri::command]
fn close_dashboard(app: AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("main") {
        w.destroy().map_err(|e| e.to_string())?;
        note_closed(&app, "Closed with X or Hide to tray.");
    }
    Ok(())
}
/// Logs how the window closed, and says once per run that the app is still in the tray.
fn note_closed(app: &AppHandle, how: &str) {
    static TOLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if let Some(hub) = app.try_state::<Hub>() {
        let first = !TOLD.swap(true, std::sync::atomic::Ordering::Relaxed);
        let body = format!("{how} Still running next to the clock; click its icon to reopen.");
        let toast = first && !muted(&hub.data);
        push_notice(app, &hub.data, "info", "Window closed".into(), body, toast);
    }
}
#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0)
}
fn open_window(app: &AppHandle) -> tauri::Result<()> {
    // Fresh readings every time the dashboard opens, from any path (launch, tray, second instance).
    if let Some(hub) = app.try_state::<Hub>() {
        let _ = hub.tx.send(Command::Refresh);
    }
    if let Some(w) = app.get_webview_window("main") {
        w.show()?;
        w.unminimize()?;
        w.set_focus()?;
    } else {
        WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
            .title("Peripheral Hub")
            .decorations(false)
            .inner_size(1250., 880.)
            .min_inner_size(900., 680.)
            .center()
            // Software rendering: the dashboard is mostly static, and WebView2's GPU process held
            // ~170 MB for it. Tauri's default flags are repeated because this call replaces them.
            .additional_browser_args(
                "--disable-gpu --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection",
            )
            .build()?;
    }
    Ok(())
}
/// A 32x32 RGBA tray icon showing a battery percentage in its status color.
fn battery_icon(percent: u8, color: [u8; 3]) -> Vec<u8> {
    const SIZE: usize = 32;
    // 3x5 pixel digits, one row per octal digit.
    const DIGITS: [u16; 10] = [
        0o75557, 0o26227, 0o71747, 0o71717, 0o55711, 0o74717, 0o74757, 0o71111, 0o75757, 0o75717,
    ];
    let mut px = vec![0u8; SIZE * SIZE * 4];
    let mut dot = |x: usize, y: usize, c: [u8; 3]| {
        px[(y * SIZE + x) * 4..][..4].copy_from_slice(&[c[0], c[1], c[2], 255])
    };
    // A dark tile keeps the digits readable on light and dark taskbars.
    for y in 0..SIZE {
        for x in 0..SIZE {
            let edge = |v: usize| v.min(SIZE - 1 - v);
            if edge(x) + edge(y) >= 4 {
                dot(x, y, [17, 23, 20])
            }
        }
    }
    // (glyph, columns): the 1 in 100 is one column wide so all three digits fit.
    let glyphs: Vec<(u16, usize)> = if percent >= 100 {
        vec![(0o11111, 1), (DIGITS[0], 3), (DIGITS[0], 3)]
    } else {
        percent
            .to_string()
            .bytes()
            .map(|b| (DIGITS[(b - b'0') as usize], 3))
            .collect()
    };
    let columns = glyphs.iter().map(|g| g.1 + 1).sum::<usize>() - 1;
    let (w, h) = ((30 / columns).min(5), 5);
    let mut left = (SIZE - columns * w) / 2;
    for (rows, cols) in glyphs {
        for y in 0..5 * h {
            for x in 0..cols * w {
                if rows >> ((4 - y / h) * 3 + cols - 1 - x / w) & 1 == 1 {
                    dot(left + x, (SIZE - 5 * h) / 2 + y, color)
                }
            }
        }
        left += (cols + 1) * w;
    }
    px
}
/// A battery level for the tray tooltip.
fn level(r: &model::Reading, last: Option<&Sample>) -> String {
    match (r.percent, r.cable, last) {
        (Some(v), Some(true), _) => format!("{v}% (cable in)"),
        (Some(v), ..) => format!("{v}%"),
        (None, _, Some(s)) => format!("{}% (last known)", s.percent),
        _ => "?".into(),
    }
}
/// The tray tooltip: the battery of each device this PC has.
fn tooltip(s: &Snapshot) -> String {
    [
        ("Mouse", &s.mouse, &s.mouse_last),
        ("Headset", &s.headset, &s.headset_last),
    ]
    .into_iter()
    .filter(|(_, r, last)| r.present || last.is_some())
    .fold("Peripheral Hub".into(), |text, (name, r, last)| {
        format!("{text} | {name} {}", level(r, last.as_ref()))
    })
}
/// The battery the tray icon shows: the lowest one, looking at devices off the cable first.
fn tray_battery(s: &Snapshot, c: &Config) -> Option<(u8, [u8; 3])> {
    let (charging, percent) = [&s.mouse, &s.headset]
        .into_iter()
        .filter_map(|r| Some((r.cable == Some(true), r.percent?)))
        .min()?;
    let color = if charging || percent > c.low {
        [185, 247, 127]
    } else if percent > c.critical {
        [255, 212, 59]
    } else {
        [255, 107, 107]
    };
    Some((percent, color))
}
fn tray_menu(app: &AppHandle, c: &Config) -> tauri::Result<Menu<tauri::Wry>> {
    let open = MenuItem::with_id(app, "open", "Open dashboard", true, None::<&str>)?;
    let refresh = MenuItem::with_id(app, "refresh", "Refresh peripherals", true, None::<&str>)?;
    let profiles = Submenu::with_id(app, "profiles", "Profile", c.profile_shows())?;
    for p in &c.profiles {
        profiles.append(&CheckMenuItem::with_id(
            app,
            format!("profile:{}", p.name),
            p.name.replace('&', "&&"),
            true,
            p.name == c.profile,
            None::<&str>,
        )?)?;
    }
    let dark = CheckMenuItem::with_id(
        app,
        "lights",
        "All lights off",
        true,
        c.lights_off,
        None::<&str>,
    )?;
    let mute = CheckMenuItem::with_id(
        app,
        "mute",
        "Mute notifications",
        true,
        c.quiet,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, "quit", "Exit Peripheral Hub", true, None::<&str>)?;
    let line = PredefinedMenuItem::separator(app)?;
    Menu::with_items(
        app,
        &[
            &open, &refresh, &line, &dark, &profiles, &mute, &line, &quit,
        ],
    )
}
/// Changes the settings from the tray menu.
fn change_config(app: &AppHandle, change: impl FnOnce(&mut Config)) {
    let hub = app.state::<Hub>();
    let Some(mut config) = hub.data.lock().ok().map(|d| d.config.clone()) else {
        return;
    };
    change(&mut config);
    if let Err(e) = apply_config(app, config, false) {
        push_notice(app, &hub.data, "warning", "Settings".into(), e, true)
    }
}
fn create_tray(app: &AppHandle, config: &Config) -> tauri::Result<()> {
    let menu = tray_menu(app, config)?;
    let icon = Image::from_bytes(ICON)?;
    TrayIconBuilder::with_id("hub-tray")
        .icon(icon)
        .tooltip("Peripheral Hub")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => {
                let _ = open_window(app);
            }
            "refresh" => {
                let _ = app.state::<Hub>().tx.send(Command::Refresh);
            }
            "lights" => change_config(app, |c| c.lights_off = !c.lights_off),
            "mute" => change_config(app, |c| c.quiet = !c.quiet),
            "quit" => app.exit(0),
            id => {
                if let Some(name) = id.strip_prefix("profile:") {
                    change_config(app, |c| {
                        c.use_profile(name);
                    })
                }
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let _ = open_window(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}
fn existing_notices() -> Vec<Notice> {
    let log = fs::read_to_string(model::root().join("notifications.log")).unwrap_or_default();
    log.lines()
        .rev()
        .take(100)
        .filter_map(|line| {
            let mut parts = line.splitn(4, " | ");
            Some(Notice {
                time: parts.next()?.parse().ok()?,
                title: parts.next()?.into(),
                body: parts.next()?.into(),
                // Lines from older versions have no kind.
                kind: parts.next().unwrap_or("info").into(),
            })
        })
        .collect()
}
pub fn run() -> tauri::Result<()> {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            let _ = open_window(app);
        }))
        .invoke_handler(tauri::generate_handler![
            dashboard,
            save_settings,
            refresh_devices,
            resend_mouse,
            save_keyboard,
            set_headset,
            tune,
            battery_history,
            hardware_report,
            fans,
            start_fans,
            memory,
            start_memory,
            test_notification,
            open_page,
            save_backup,
            close_dashboard,
            quit
        ])
        .setup(|app| {
            fs::create_dir_all(model::root())?;
            register_toast_identity(app.handle());
            let config = model::load_config(&model::root().join("settings.json"));
            let startup = config.startup;
            create_tray(app.handle(), &config)?;
            let data = Arc::new(Mutex::new(Dashboard {
                config: config.clone(),
                snapshot: Snapshot::default(),
                notices: existing_notices(),
            }));
            let (tx, rx) = mpsc::channel();
            let (events_tx, events_rx) = mpsc::channel();
            let (keys, shortcut_tx) = (config.shortcuts.clone(), events_tx.clone());
            let worker = thread::spawn(move || devices::worker(config, rx, events_tx));
            let shortcuts = Shortcuts::start(
                {
                    let app = app.handle().clone();
                    move |action| {
                        change_config(&app, |c| match action {
                            "lights" => c.lights_off = !c.lights_off,
                            "next" => c.step_profile(1),
                            _ => c.step_profile(-1),
                        })
                    }
                },
                move |keys| {
                    let text = format!("Another program already uses {keys}. Pick other keys.");
                    let _ = shortcut_tx.send(Event::Reply("Shortcuts", Err(text)));
                },
            );
            app.manage(Hub {
                data: data.clone(),
                tx,
                shortcuts,
                worker: Mutex::new(Some(worker)),
            });
            app.state::<Hub>().shortcuts.set(&keys);
            let handle = app.handle().clone();
            thread::spawn(move || {
                let mut shown = None;
                while let Ok(event) = events_rx.recv() {
                    match event {
                        Event::Snapshot(s) => {
                            let hint = tooltip(&s);
                            let mut battery = None;
                            if let Ok(mut d) = data.lock() {
                                battery = tray_battery(&s, &d.config);
                                d.snapshot = s;
                            }
                            if let Some(tray) = handle.tray_by_id("hub-tray") {
                                let _ = tray.set_tooltip(Some(hint));
                                if battery != shown {
                                    let icon = match battery {
                                        Some((percent, color)) => Some(Image::new_owned(
                                            battery_icon(percent, color),
                                            32,
                                            32,
                                        )),
                                        None => Image::from_bytes(ICON).ok(),
                                    };
                                    let _ = tray.set_icon(icon);
                                    shown = battery;
                                }
                            }
                            let _ = handle.emit("hub-changed", ());
                        }
                        Event::Alert(kind, title, body) => {
                            let toast = !muted(&data);
                            push_notice(&handle, &data, kind, title, body, toast)
                        }
                        Event::Reply(title, result) => {
                            let error = result.is_err();
                            let body = result.unwrap_or_else(|e| e);
                            // An open dashboard shows the result itself.
                            let text = format!("{title}: {body}");
                            let _ = handle.emit("hub-result", Outcome { title, text, error });
                            // Success is only worth a pop-up where you asked for it.
                            let toast = error && !muted(&data) && !dashboard_open(&handle);
                            let kind = if error { "warning" } else { "info" };
                            push_notice(&handle, &data, kind, title.into(), body, toast)
                        }
                    }
                }
            });
            // The installed build takes over the login entry; dev builds leave it alone.
            if cfg!(not(debug_assertions)) && startup {
                let _ = autostart(true);
            }
            if !std::env::args().any(|a| a == "--tray") {
                open_window(app.handle())?;
            }
            Ok(())
        })
        .on_window_event(|w, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = w.destroy();
                note_closed(
                    w.app_handle(),
                    "Closed by Alt+F4, the taskbar or another program.",
                );
            }
        })
        .build(tauri::generate_context!())?;
    app.run(|app, event| {
        if let tauri::RunEvent::ExitRequested { code, api, .. } = event {
            if code.is_none() {
                api.prevent_exit();
            } else if let Some(hub) = app.try_state::<Hub>() {
                let _ = hub.tx.send(Command::Exit);
                if let Ok(mut worker) = hub.worker.lock() {
                    if let Some(w) = worker.take() {
                        let _ = w.join();
                    }
                }
            }
        }
    });
    Ok(())
}
#[cfg(test)]
mod tray_tests {
    use super::*;
    use crate::model::Reading;
    #[test]
    fn tooltip_level() {
        let last = crate::model::Sample {
            time: 1,
            device: "mouse".into(),
            percent: 67,
            cable: Some(false),
        };
        let live = |percent, cable| Reading {
            percent,
            cable,
            ..Default::default()
        };
        assert_eq!(level(&live(Some(70), Some(false)), Some(&last)), "70%");
        assert_eq!(level(&live(Some(70), Some(true)), None), "70% (cable in)");
        assert_eq!(level(&live(None, None), Some(&last)), "67% (last known)");
        assert_eq!(level(&live(None, None), None), "?");
        let mut s = Snapshot::default();
        assert_eq!(tooltip(&s), "Peripheral Hub");
        s.mouse_last = Some(last);
        assert_eq!(tooltip(&s), "Peripheral Hub | Mouse 67% (last known)");
    }
    #[test]
    fn icon_shows_the_battery_that_needs_charging() {
        let c = Config::default(); // low 20, critical 10
        let read = |percent, cable| Reading {
            present: true,
            percent,
            cable: Some(cable),
            ..Default::default()
        };
        let show = |mouse, headset| {
            let s = Snapshot {
                mouse,
                headset,
                ..Default::default()
            };
            tray_battery(&s, &c)
        };
        const GREEN: [u8; 3] = [185, 247, 127];
        assert_eq!(show(read(None, false), read(None, false)), None);
        assert_eq!(
            show(read(Some(88), false), read(Some(42), false)),
            Some((42, GREEN))
        );
        // The headset is already charging, so the mouse is the one to watch.
        let (mouse, headset) = (read(Some(15), false), read(Some(5), true));
        assert_eq!(show(mouse, headset.clone()), Some((15, [255, 212, 59])));
        assert_eq!(show(read(None, false), headset), Some((5, GREEN)));
        // Digits stay inside the icon at every level.
        for p in 0..=100 {
            assert_eq!(battery_icon(p, GREEN).len(), 32 * 32 * 4);
        }
    }
}
