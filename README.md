# Peripheral Hub Studio

A small Windows app for battery levels, mouse settings and RGB lighting across brands, without running each maker's software. It is a Tauri 2 app: a React and Mantine dashboard on a Rust worker that talks to the devices. Closing the dashboard frees its memory; the worker and the tray icon keep running.

## Download

Get the Windows installer from the [latest release](https://github.com/Mohammad-Houry1/peripheral-hub/releases/latest). It isn't signed, so Windows may ask you to choose **More info**, then **Run anyway**.

## Supported hardware

| | |
| --- | --- |
| [Motherboards](docs/supported/motherboards.md) | ASUS, ASRock, Gigabyte, MSI, by socket: AM5, AM4, LGA 1851, 1700, 1200, 1151 |
| [Graphics cards](docs/supported/graphics-cards.md) | NVIDIA and AMD cards of ASRock, ASUS, Colorful, EVGA, Gainward, GALAX, Gigabyte, KFA2, Manli, MSI, Palit, PNY, PowerColor, Sapphire, Zotac |
| [Keyboards](docs/supported/keyboards.md) | ASUS, Corsair, HyperX, Logitech, Razer, SteelSeries, Keychron, and budget brands: Akko, Attack Shark, Epomaker, MonsGeek, Redragon, Yunzii and more |
| [Mice](docs/supported/mice.md) | ASUS, Bloody, Cooler Master, Corsair, Gigabyte, Glorious, HyperX, Logitech, Razer, Redragon, Roccat, SteelSeries |
| [Headsets](docs/supported/headsets.md) | Audeze, Corsair, HyperX, Logitech, Razer, Sony, SteelSeries |
| [Mousepads and accessories](docs/supported/accessories.md) | ASUS, Bloody, Corsair, HyperX, Razer, Roccat, SteelSeries |
| [Fans, coolers and light hubs](docs/supported/cooling.md) | AMD, Corsair, Lian Li, NZXT, Thermaltake |
| [RAM](docs/supported/ram.md) | Corsair, G.Skill, GeIL, HyperX, Kingston, TEAMGROUP, XPG. Needs an extra driver |

Models marked ✅ on those pages were tried on real hardware. The others are new and need people to try them. `HARDWARE.md` explains how to add a model.

## Build it yourself

Exit any running Peripheral Hub from its tray menu first: two copies would send competing commands. Close Glorious CORE, NGENUITY and Razer utilities before testing device commands.

Prerequisites: Windows 10/11 x64, Node.js 20+, Rust stable (MSVC), Visual Studio Build Tools with Desktop development with C++, and Microsoft Edge WebView2.
```powershell
npm ci
npm run tauri dev
```

To build your Windows setup afterward (this also keeps your Windows username out of the program, so it is safe to share):

```powershell
npm run installer
```

The installer appears under `src-tauri/target/release/bundle/nsis/`. It is unsigned unless you configure a signing certificate. The version number comes from `package.json`; keep `src-tauri/Cargo.toml` the same.

### UI-only browser preview

```powershell
npm ci
npm run dev
```

Visit http://localhost:1420. The preview uses simulated readings and says so at the top. The desktop app never shows invented values; if its backend fails, it shows the error.

## App structure

- `src/App.jsx`: the window around the pages: navigation, saving, sending commands, pop-up messages and confirmations.
- `src/pages/`: one folder per page (Overview, Device, Lighting, Profiles, Activity, Fans, Settings), with the parts only that page uses in its `components/`.
- `src/components/`: parts shared by several pages.
- Styles: each component has its own `.module.css` beside it. `src/shared.module.css` holds what several use, `src/global.css` the page basics.
- `src/lighting.js`, `src/readings.js`, `src/sent.js`, `src/updates.js`, `src/useDraft.js`: effects, colors and profiles; battery and time text; mouse and headset values; the update check; lighting that isn't applied yet.
- `src/api.js`: calls to the Rust side, and the simulated ones for the browser preview.
- `support/`: every supported model, built into the Rust worker. `npm run support` makes the pages in `docs/supported/` from it.
- `src/devices.js`: icon, drawing and color for each kind of device, default settings and the keyboard layout.
- `src-tauri/src/studio.rs`: app, tray, settings file, notifications and commands.
- `src-tauri/src/devices/`: the worker. `mod.rs` runs its threads: `lighting` drives the lights, `lights` those of other brands' devices, and `monitor` handles batteries, alerts, history, and mouse and headset settings. The other files each hold one kind of device, the effects or the history.
- `src-tauri/src/model.rs`: settings, profiles and battery alert rules.
- `src-tauri/src/protocol.rs`, `boards.rs`, `peripherals.rs`, `gpu/`: what is sent to the original devices, to motherboards, to other brands' devices (`gear.rs` has the budget brands, mousepads and fans), and to graphics cards. `gpu/fans.rs` reads and controls the cards' fans.
- `src-tauri/src/tuning.rs`, `devices/tune.rs`: DPI, polling rate, buttons and keys of other brands' mice and keyboards.
- `src-tauri/src/ram.rs`, `helper.rs`: the lights on memory sticks, and the second copy of the app with administrator rights that they and the fans need.
- `src-tauri/src/hardware.rs`, `shortcuts.rs`: finding the hardware in this PC, and system-wide shortcuts.

## What works in the UI and what is experimental

`HARDWARE.md` lists which commands have been confirmed on real devices and which haven't.

- Glorious Model D Wireless, VID 258A, PID 2012 wired/2023 receiver: battery query and explicit RGB, DPI stages, polling, debounce and sleep-timeout writes. The mouse can't report its settings, so the fields show the last values sent from this PC. Settings that differ from the last ones sent go out when you apply them or switch profile, and wait if the mouse is asleep. The first write asks for confirmation, and the backend always requires a valid battery response on the same HID channel before writing. No claim is made that a successful transfer means hardware acceptance.
- Razer Barracuda X 2022, VID 1532 PID 0552: passive battery telemetry by default. Active requests are opt-in experimental; can affect audio. Disable and reconnect the receiver if audio drops. Built-in sounds, a 10-band equalizer, do not disturb and auto power-off (never, or 5 to 60 minutes) can be set and are read back to check. The owner confirmed that 0.9.0 works with this headset. Charge cable state is not proof of battery completion.
- HyperX Alloy Origins Core, VID 03F0 PID 098F: USB presence and opt-in live lighting sent through `HidD_SetOutputReport`. The app animates all 12 effects itself: Static, Per-key, seven animated ones and three that react to key presses. All but the key-press effects can also be saved to one of the keyboard's 3 onboard profiles, with optional game mode, to play without the app. Key positions follow OpenRGB's ANSI table. Optional sync copies the closest match to the Glorious mouse's onboard lighting, and tries again later if the mouse is asleep.
- Gigabyte RTX 3070 Eagle OC, PCI 10DE:2484, subsystem 1458:404E: opt-in control of the card's light (one color) through NVIDIA's driver while the app runs, synced or with its own effect. The chip answers its identity query, but the owner hasn't confirmed a color change yet.
- Gigabyte Z890 EAGLE WIFI7 PLUS lighting chip, VID 048D PID 5711: opt-in control of six zones (three addressable headers, the 12 V RGB header, chipset and I/O cover) while the app runs. Each zone follows the keyboard lighting or has its own effect, one color at a time. Pauses while OpenRGB or SignalRGB runs. All zones showed green on the owner's PC on 2026-12-22; red and blue aren't confirmed yet.

- Everything else in `docs/supported/`: opt-in, under Lighting. New and not yet tried on real devices. While OpenRGB, SignalRGB or the maker's own app runs, the app leaves those devices alone.

### Profiles, tray and notifications

- **Profiles:** "Main" always exists, and you can add up to 11 more. A profile stores the keyboard lighting, the mouse's settings and lighting, and the look of each motherboard zone, the graphics card and each other device. Changes are saved to the active one. You can rename a profile, and undo a deletion for a few seconds. You switch profiles yourself: on the Profiles page, from the tray or with a shortcut. There are no automatic, scheduled or per-game profiles.
- **Fans:** shows the graphics card's temperature and fan speeds. On NVIDIA cards you can also set one speed, or a speed for each temperature. Windows asks for permission each time the app starts controlling them. Fans aren't part of profiles, and motherboard fans aren't supported.
- **RAM lights:** an extra under Lighting > RAM. They need the free PawnIO driver, which FACEIT's anti-cheat blocks, and Windows asks for permission each time the app starts. The app doesn't install the driver.
- **All lights off:** in the top bar, in the tray and as a shortcut. It darkens every light the app controls, and the dashboard names the ones it can't.
- **Shortcuts:** set your own keys under Settings for lights off, next profile and previous profile. They work in any program and need Ctrl or Alt.
- **Backup:** Settings saves all settings and profiles to one file and restores them from it.
- **Updates:** the dashboard asks GitHub for the newest version at most once a day and shows a button if there is one. You can turn this off in Settings.
- **Tray:** the icon shows the lowest battery among the devices that aren't charging, in green, yellow (low) or red (critical). The menu switches profiles, turns all lights off and mutes notifications.
- **Notifications:** low and critical battery, 100% while on the cable, cable in or out, device connected or lost, and battery readings paused by Glorious CORE or Razer software. Clicking one opens the dashboard. Muting stops the Windows pop-ups; everything is still logged in Activity, which shows device alerts first and your own commands under "Everything". Command results appear in the dashboard while it is open.
- **Apply and Reset:** lights, the mouse, headset settings, equalizers and fan speeds only change when you press Apply. Reset fills in the defaults, which you then apply too. Lighting you haven't applied yet waits while you look at other pages, and Discard drops it. Switching profiles, "All lights off" and the app's own settings still work at once.
- **Headset settings:** noise cancelling, own voice, equalizer, microphone, volume limiter, auto power-off and more, on the headset's page. Each model shows only what it is known to have; the [headset list](docs/supported/headsets.md) says which.
- **Mouse and keyboard settings:** DPI, polling rate, buttons, keys and sleep of other brands, on the device's page. Each model shows only what it is known to have; the [mouse](docs/supported/mice.md) and [keyboard](docs/supported/keyboards.md) lists say which.
- **Sleeping devices:** the dashboard and the tray tooltip keep showing the last recorded level, marked "last known". The tray icon shows live readings only.
- **Battery history:** a reading is saved when it changes, or every 10 minutes if it doesn't. "Time left" uses the average drain of the past 7 days of wireless use.

Not included: automation rules, macros, button remapping on the Model D and Alloy Origins, and game and chat balance on headsets.

Persistent data is reused from `%LOCALAPPDATA%\PeripheralHub`: `settings.json`, `mouse.json` (the last values sent to the mouse), `headset.json` (the last settings sent to each headset), `tuning.json` (the same for mice that can't report theirs, and what changed keys did before), `keyboard-lights.json` (the own effects of keyboards that need them put back), `battery-history.json`/`.csv`, `notifications.log`. If `settings.json` can't be read, the app keeps a copy as `settings.damaged.json` before starting with defaults. The Barracuda X's last power-off time and the unread marker are kept in the WebView's local storage. The hardware report under Settings has no serial numbers, paths or Bluetooth devices, and is only sent if you send it. There is no cloud account or telemetry; the update check is the only internet request.

## Validation commands

```powershell
npm run build
cd src-tauri
cargo test --bin peripheral-hub-studio
cargo clippy --bin peripheral-hub-studio
```

The Rust tests cover the report encoders, memory lights against simulated sticks, sending and retrying mouse settings, every other brand's packets, Logitech against a simulated mouse, shortcuts, lighting running apart from battery work, alert rules, time-left estimate, history thinning, fan speed limits, tray icon, settings recovery and profiles. `tests/browser-smoke.py` clicks through the browser preview; it needs Playwright, and also checks that failed writes, damaged saved values, page crashes and invalid settings are handled. GitHub runs the build and all of these checks on every change to `main` (`.github/workflows/checks.yml`). No automated test talks to real devices; see `HARDWARE.md` for what was confirmed by hand.
