# Peripheral Hub Studio — v0.3.0

A redesigned Windows peripheral control center with a React/Mantine frontend, CSS Modules, Lucide icons and locally bundled real product photography, backed by the Rust HID worker from v0.2. The new desktop application uses Tauri 2/WebView2 instead of old Win32 form controls. Closing the dashboard destroys the webview window; the native Rust worker and tray icon stay running, with reopening from the tray. `HARDWARE.md` has memory and CPU measurements.

## Download

Get the Windows installer from the [latest release](https://github.com/Mohammad-Houry1/peripheral-hub/releases/latest). It isn't signed, so Windows may ask you to choose **More info**, then **Run anyway**. The app only controls the hardware listed in [src/hardware.json](src/hardware.json); see `HARDWARE.md` to add more.

## Build it yourself

**Before starting, exit the previous Peripheral Hub v0.2 from its system-tray menu.** Closing its window is not enough. Running both versions can cause competing HID queries and conflicting settings writes. Close Glorious CORE, NGENUITY, OpenRGB and Razer utilities before testing device-specific commands; keep them installed as fallback.

Prerequisites: Windows 10/11 x64, Node.js 20+, Rust stable (MSVC), Visual Studio Build Tools with Desktop development with C++, and Microsoft Edge WebView2.
```powershell
npm ci
npm run tauri dev
```

To build your Windows setup afterward (this also keeps your Windows username out of the program, so it is safe to share):

```powershell
npm run installer
```

Tauri's NSIS setup should be generated under `src-tauri/target/release/bundle/nsis/` on a supported Windows build machine. The installer will be unsigned unless you configure a signing certificate. Windows build and physical device integration must be verified locally.

### UI-only browser preview

```powershell
npm ci
npm run dev
```

Visit http://localhost:1420. The browser preview is intentionally labeled **PREVIEW MODE** and uses simulated readings, with simulated controls. The native desktop does not fall back to invented battery values. The `api.js` boundary is responsible for routing Tauri invocations vs. preview data. If the desktop backend fails, the app displays an error.

## App structure

- `src/App.jsx` — the window around the pages: navigation, saving, sending commands, pop-up messages and confirmations.
- `src/pages/` — one folder per page (Overview, Device, Lighting, Profiles, Activity, Settings), with the parts only that page uses in its `components/`.
- `src/components/` — parts shared by several pages.
- `src/lighting.js`, `src/readings.js`, `src/sent.js` — effects and colors, battery and time text, and the last values sent to the devices.
- `src/ErrorBoundary.jsx` — keeps a crash on one page from blanking the window.
- `src/App.module.css`, `src/global.css` — responsive original design.
- `src/api.js` — Tauri command bridge and distinctly marked browser-preview adapter.
- `src/hardware.json` — every supported device, read by the dashboard and the Rust worker. `HARDWARE.md` explains how to add one.
- `src/devices.js` — icons and colors for each kind of device, default settings and the keyboard layout.
- `src/assets/` — real product photographs, image sources documented in `ASSETS.md`.
- `src-tauri/src/studio.rs` — Tauri app, state, tray, configuration, notifications and commands.
- `src-tauri/src/devices.rs` — Windows HID worker on two threads: `lighting` drives the lights, `monitor` handles batteries, alerts, history, and mouse and headset settings.
- `src-tauri/src/hardware.rs` — reads `src/hardware.json` and finds which of it this PC has.
- `src-tauri/src/protocol.rs` — existing report codecs and tests, with serialized mouse actions.
- `src-tauri/src/model.rs` — config, battery alert gate, history and estimates.

## What works in the UI and what is experimental

The frontend connects to the real Rust worker in the desktop app. Device detection, battery-reading display, refresh requests, thresholds, notification log, battery history chart, Windows Sound Settings, lighting profiles, tray controls and startup registration are wired. `HARDWARE.md` lists which commands have been confirmed on real devices and which haven't:

- Glorious Model D Wireless, VID 258A, PID 2012 wired/2023 receiver: battery query and explicit RGB, DPI stages, polling, debounce and sleep-timeout writes. The mouse can't report its settings, so the fields start with the last values sent from this PC. The first write asks for confirmation, and the backend always requires a valid battery response on the same HID channel before writing. No claim is made that a successful transfer means hardware acceptance.
- Razer Barracuda X 2022, VID 1532 PID 0552: passive battery telemetry by default. Active requests are opt-in experimental; can affect audio. Disable and reconnect the receiver if audio drops. Auto power-off (never, or 5 to 60 minutes) can be set and is read back to check. Charge cable state is not proof of battery completion.
- HyperX Alloy Origins Core, VID 03F0 PID 098F: USB presence and opt-in live lighting sent through `HidD_SetOutputReport`. The app animates all 12 effects itself: Static, Per-key, seven animated ones and three that react to key presses. All but the key-press effects can also be saved to one of the keyboard's 3 onboard profiles, with optional game mode, to play without the app. Key positions follow OpenRGB's ANSI table. Optional sync copies the closest match to the Glorious mouse's onboard lighting, and tries again later if the mouse is asleep.
- Gigabyte RTX 3070 Eagle OC, PCI 10DE:2484, subsystem 1458:404E: opt-in control of the card's light (one color) through NVIDIA's driver while the app runs, synced or with its own effect. Only this exact card is supported. The chip answers its identity query, but the owner hasn't confirmed a color change yet.
- Gigabyte Z890 EAGLE WIFI7 PLUS lighting chip, VID 048D PID 5711: opt-in control of six zones (three addressable headers, the 12 V RGB header, chipset and I/O cover) while the app runs. Each zone follows the keyboard lighting or has its own effect, one color at a time. Pauses while OpenRGB or SignalRGB runs. All zones showed green on the owner's PC on 2026-12-22; red and blue aren't confirmed yet.

### Profiles, tray and notifications

- **Profiles:** "Main" always exists, and you can add up to 11 more. A profile stores the keyboard lighting, which synced parts (mouse, motherboard zones) follow. Zones' own effects aren't part of a profile. Keyboard lighting changes are saved to the active one. You can rename a profile, and undo a deletion for a few seconds. You switch profiles yourself, on the Profiles page or from the tray menu. There are no automatic, scheduled or per-game profiles.
- **Tray:** the icon shows the lowest battery among the devices that aren't charging, in green, yellow (low) or red (critical). The menu switches profiles and mutes notifications.
- **Notifications:** low and critical battery, 100% while on the cable, cable in or out, device connected or lost, and battery readings paused by Glorious CORE or Razer software. Clicking one opens the dashboard. Muting stops the Windows pop-ups; everything is still logged in Activity, which shows device alerts first and your own commands under "Everything". Command results appear in the dashboard while it is open.
- **Sleeping devices:** the dashboard and the tray tooltip keep showing the last recorded level, marked "last known". The tray icon shows live readings only.
- **Battery history:** a reading is saved when it changes, or every 10 minutes if it doesn't. "Time left" uses the average drain of the past 7 days of wireless use.

Automation rules, keyboard macros, button remaps, headset EQ, direct mic/volume controls and other manufacturer features remain unimplemented. Windows Sound Settings is an actual OS link, not direct headset adjustment.

Persistent data is reused from `%LOCALAPPDATA%\PeripheralHub`: `settings.json`, `battery-history.json`/`.csv`, `notifications.log`, `hardware-inventory.json`. If `settings.json` can't be read, the app keeps a copy as `settings.damaged.json` before starting with defaults. The last mouse and headset values sent and the unread marker are kept in the WebView's local storage. No serials or paths are in the diagnostic inventory. App has no cloud or telemetry. Do not run v0.2 and v0.3 together.

## Protocol references

The code preserves v0.2 research-based protocol logic. See `HARDWARE.md` for sources and limitations. Product images are included locally for personal reference; see `ASSETS.md`. For public redistribution, review the source images' respective copyright/usage terms or replace them with your own product photos.

## Validation commands

```powershell
npm run build
cd src-tauri
cargo test --bin peripheral-hub-studio
cargo check
```

The Rust tests cover the report encoders, mouse sync retries, lighting running apart from battery work, alert rules, time-left estimate, history thinning, tray icon, settings recovery and profiles. `tests/browser-smoke.py` clicks through the browser preview; it needs Playwright, and also checks that failed writes, damaged saved values, page crashes and invalid settings are handled. No automated test talks to real devices; see `HARDWARE.md` for what was confirmed by hand.
