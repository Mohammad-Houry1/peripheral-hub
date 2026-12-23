# Hardware integration

What the Rust backend sends to each device, where each command comes from, and what has been confirmed on real hardware. For setup, the dashboard, profiles and notifications, see README.md.

## Device IDs and implemented scope

These three have a page of settings and were tried on real hardware. Everything else the app supports is in [docs/supported](docs/supported/README.md).

| Device | Exact target | Integration |
| --- | --- | --- |
| Glorious Model D Wireless | 258A:2012 cable and 258A:2023 receiver, MI_02, vendor usage, 65-byte feature report | Battery, charge flag, RGB effects with cable and wireless brightness, 1-6 DPI stages with a color each, active stage, 125/250/500/1000 Hz, debounce 0-32 ms, sleep timeout |
| Razer Barracuda X 2022 | 1532:0552, MI_03, FF00 usage 0/1, 64-byte input/output | Passive telemetry, optional experimental rate-limited active query, auto power-off; cable state is not proof of charging complete |
| HyperX Alloy Origins Core HP | 03F0:098F, MI_02, FF13, 65-byte output report | Presence, live per-key RGB with app-rendered effects, save to onboard profiles 1-3 with game mode; no battery because wired |

The app never invents battery numbers, and a successful transfer isn't proof that a device changed its setting. If a live keyboard write fails, for example after a replug, the app reconnects at the next scan.

Not implemented: mouse button remapping, keyboard key remapping, macros, headset volume, EQ and mic controls, and any other kind of hardware (fans, monitors, controllers). Firmware updates and receiver pairing are out of scope. Keep the manufacturer apps installed for these.

## Adding a device

Every supported model is in a list in `support/`, which is built into the app. The pages in [docs/supported](docs/supported/README.md) are made from the same lists. A model that works like one already listed needs one line there and no code.

| List | One line is enough if | What to fill in |
| --- | --- | --- |
| `mice.json`, `keyboards.json`, `headsets.json` | Its lights or battery work like those of a listed model | `usb`: its IDs, with cable and with receiver. `light` and `battery`: copied from the model it works like. `"full": true` only for a mouse, headset or keyboard that does everything the three original devices do |
| `motherboards.json` | It has a Gigabyte RGB Fusion 2 or MSI Mystic Light USB chip | `name` exactly as Windows reports it, `socket`, `chip`, and each light's name with its number in the chip |
| `graphics-cards.json` | It's a card with the same kind of light chip as a listed one | `pci` and `subsystem` IDs, `chip`, and the chip's I2C `address` in hex |

ASUS and ASRock boards and Logitech devices need no line: they tell the app what they have.

1. **Get the IDs on that PC**: Settings > Hardware report > Copy report. "Not in the list" marks what the app doesn't know. Without the app, in PowerShell:

   ```powershell
   Get-PnpDevice -PresentOnly | Where-Object InstanceId -match '^(USB|HID)\\VID' | Select-Object FriendlyName, InstanceId
   (Get-CimInstance Win32_BaseBoard).Product
   (Get-CimInstance Win32_VideoController).PNPDeviceID
   ```

   `VID_258A&PID_2023` is written `258A:2023`. For a card, `VEN_10DE&DEV_2484&SUBSYS_404E1458` is `pci` `10DE:2484` and `subsystem` `1458:404E` (the last two parts swap places).
2. **Check that it works the same way** in public research on that exact model. Don't guess: a wrong line sends commands to the wrong part.
3. **Add the line**, then run `npm run support` to update the pages. Set `"tested": true` only after trying it on the real thing.
4. **Test it.** `cargo test` in `src-tauri` checks the lists, and `cargo test this_pc -- --ignored --nocapture` prints what the app recognizes without sending anything. Then try each feature on the device itself.

A device that speaks another protocol needs code:

| Feature | Where |
| --- | --- |
| Lights and battery of a keyboard, mouse or headset | A new `Lamp` or `Battery` in `peripherals.rs`: only the packets, with a test. Finding the device, effects, pausing for the maker's app and the pages come with it |
| Logitech | `devices/logitech.rs` |
| Motherboard lights | Packets in `boards.rs`, sending in `devices/board.rs` |
| Graphics card light | `gpu/chips.rs`: what to send, how the chip says it's there and, if it keeps every change, an entry in `saves` |
| Every setting of a mouse, headset or keyboard | `devices/mouse.rs`, `devices/headset.rs`, `devices/keyboard.rs` and `protocol.rs` |

Never send a command that saves to a device's memory from the live lighting, and never use one whose meaning isn't known.

## Protocol research and acknowledgments

Protocol information was consulted from original open-source research, with independent Rust packet encoders and validation:
- [OpenMouse mouse-protocol: Glorious classic](https://github.com/OpenMouse-Project/mouse-protocol/blob/main/src/glorious-classic/index.ts) and its [HID driver](https://github.com/OpenMouse-Project/mouse-protocol/blob/main/src/drivers/glorious/classic-hid.ts) — Model D feature layout, settings, and battery response.
- [mxw](https://github.com/korkje/mxw) and [glorious-ctl](https://github.com/louis4craft/glorious-ctl) — classic Glorious protocol research.
- [Barracuda X HID observations](https://github.com/leag/razer-barracuda/blob/main/docs/PROTOCOL.md) — exact Macronix receiver framing, passive reports, and active query precautions.
- [Nightdevx barracuda-x-battery](https://github.com/nightdevx/barracuda-x-battery) and [BatteryHub](https://github.com/ferloom/Wireless-Device-Battery-Monitor) — context on polling and bridge-specific safety concerns.
- [Rigstats HyperX controller documentation](https://github.com/dvalfrid/rigstats/blob/main/docs/control-architecture.md) — exact HP keyboard report layout based on OpenRGB; hardware support in this revision is experimental.
- [HIDAPI](https://github.com/libusb/hidapi), Windows bindings (windows-sys), Serde and dependency notices in Cargo.lock. Rust dependencies retain their own licenses.

## Validated on the owner's PC (2026-12-20, v0.3 dev build)

These are notes from that day, in order; later points replace earlier ones.

- **Glorious Model D Wireless, receiver 258A:2023:** the battery query on MI_02 (usage page FFFF, 65-byte feature report) returned 92%, then 91%, not charging, once a minute. It hasn't been compared with Glorious CORE's reading yet.
- **Razer Barracuda X, 1532:0552:** the receiver opened on MI_03 (FF00, 64/64). In about 10 minutes of passive listening no battery report arrived; the receiver seems to report only when the level changes. The opt-in active query returned 39%, not charging, and the route restore was confirmed. During that query the owner noticed no audio interruption.
- **HyperX Alloy Origins Core, 03F0:098F:** detected, with the FF13 collection on MI_02 (65-byte output).
- **Conflict checks:** Glorious CORE and the Razer Central Service (`RzActionSvc`, set to start automatically) both relaunched on their own during testing. While either one runs, the matching device reading is paused.
- **Tray lifecycle (debug build):** "Hide to tray" closed all 6 WebView2 processes. The worker kept polling, at 45.6 MB working set and 6.9 MB private. Clicking the tray icon recreated the dashboard in the same process, at about 412 MB total working set, the same as before hiding. The test toast appears as "Peripheral Hub" with the app icon (its own registered AppUserModelID; the Tauri plugin labelled dev toasts "Windows PowerShell").
- **HyperX live RGB transport:** on this unit hidapi's `WriteFile` to the FF13 collection (MI_02, 65-byte output report) times out (`WaitTimedOut`) on the first frame; the interrupt OUT pipe never drains. `HidD_SetOutputReport` (control pipe) accepts all 7 `00 A2 seq 00 len` frames, so the app now sends frames that way. Frame layout matches OpenRGB's `HyperXAlloyOriginsCoreController` (which also lists 03F0:098F). Live RGB resend costs about 0.9% of one core. Owner confirmed the keyboard shows the color (2026-12-20).
- **HyperX also exposes a LampArray collection** (MI_03, usage page 0x0059, 51-byte feature report): the keyboard supports Windows Dynamic Lighting. Windows' Dynamic Lighting toggle for it is off (`AmbientLightingEnabled=0`).
- **hidapi windows-native `write()` returns `Ok(0)`** when `WriteFile` completes synchronously, so success checks must test `is_ok()`, never the byte count.
- **Mouse lighting write:** the OpenMouse-style single report had no visible effect. OpenRGB's `SinowealthGMOWController::SetMode` sequence (mode report, then wired and wireless brightness reports, 3 x 65-byte feature reports) works through the 258A:2023 receiver: owner confirmed Solid (white, green), Breathing and Rainbow wave on 2026-12-20.
- **Keyboard effects and per-key colors (2026-12-20):** the app renders every frame itself (Static with per-key colors, Breathing, Spectrum cycle, Rainbow wave) and sends it with the same transport as the solid color. Owner confirmed: painting Q lit the physical Q key (red, then blue), a painted key keeps its color when the main color changes, and the speed slider visibly changes Rainbow wave (91% vs 10%). Other keys follow OpenRGB's ANSI table and were not checked one by one. LED colors and brightness look somewhat different from the on-screen swatches (no gamma correction is applied).
- **Mouse sync:** maps Static to Solid, Breathing to Breathing, Spectrum cycle to Spectrum cycle and Rainbow wave to the mouse's Rainbow wave, written only when the mapped result changes. Owner confirmed Solid follows the keyboard color. The mouse runs effects on its own timer: Breathing on the mouse ran faster than the keyboard at the same speed setting, and Spectrum cycle colors don't line up. Only the speed byte can be set, so phase can never be locked; periods could be matched by measuring the mouse.

## Coverage against the vendor apps (2026-12-20)

Glorious CORE's own device list (`SupportDevice.DB`, entry "MODEL D WIRELESS", 258A:2012/2023) offers: lighting effects 0-8 with rate and separate wired/wireless brightness, 4 DPI stages in steps of 50 with a color per stage, polling 125-1000 Hz, lift-off, debounce, an "input latency" value, 8 remappable buttons, macros, firmware updates and receiver pairing.

| Feature | This app |
|---|---|
| Mouse lighting, speed, brightness | Yes, confirmed on hardware |
| Mouse battery | Yes, confirmed |
| DPI stages (1-6) with stage colors, active stage, polling, debounce | Same bytes as CORE (USB capture); the app sent the owner's original values on 2026-12-20, result not yet checked on the mouse |
| Lift-off distance | Removed: CORE sent no command when it was changed |
| Separate wired/wireless brightness | Yes: only the level in the already-confirmed wireless brightness report changes |
| Input latency | Not in this CORE version (0.3.8.1 firmware) |
| Mouse button remapping | No. Captured: `02 0a 03 00 01 <button> 00 <type> ...` (mouse function type 01, key type 04 `02 <mod> <usage>`); other function codes unknown |
| Mouse macros | No: CORE's recorder froze when given synthetic keys, nothing captured |
| Keyboard live lighting, per-key, Breathing, Spectrum cycle, Rainbow wave | Yes, confirmed |
| Keyboard Confetti, Swipe, Sun, Twilight and key-press Fade, Explosion, Flame | Yes, the app's own versions (not copies of NGENUITY's), not yet seen on the keyboard |
| Keyboard onboard save (profiles 1-3), game mode with Alt+Tab block | Yes, confirmed: the app saved Rainbow wave (56 frames) to profile 1 and the keyboard played it with live control off. Game mode itself not yet tried |
| Keyboard Alt+F4, Shift+Tab, Ctrl+Esc blocking | No: only Alt+Tab's byte was captured |
| Keyboard key remapping | No. Captured: Caps Lock as Escape is `01 01 29` at byte 28 of key-table chunk 1; the layout for other keys is unconfirmed |
| Keyboard macros | No: NGENUITY's recorder ignores synthetic keys, nothing captured |
| Firmware updates, receiver pairing | Never: firmware writes are out of scope |

Unknown protocols need a USB capture of NGENUITY and CORE doing each action.

## Resource use (2026-12-20, debug build, Rainbow wave animating)

- Hidden in the tray: 1 process, 0.6% of one core (0.03% of 20 cores), 6.4 MB private, 36 MB working set.
- Dashboard open: 7 processes, 1.4% of one core, 142 MB private. WebView2 runs with `--disable-gpu`; with GPU rendering its GPU process alone held 168 MB private (328 MB total).
- Unchanged keyboard frames (Static, Per-key) are resent every 500 ms as a keepalive instead of 20 times a second. Whether 500 ms is often enough for the keyboard to keep showing them still needs a look on the hardware.

## USB capture of NGENUITY 5.39 and Glorious CORE (2026-12-20)

Recorded with USBPcap while each app saved settings. The raw recording was deleted after decoding because it also held headset audio and keystrokes.

**HyperX keyboard (03F0:098F, interface 2, SET_REPORT output, replies on EP 0x83).** Every command except `A4` is answered with its first three bytes, then `02 EC AC`. Saving profile P:

1. `94 P 00 05` + 5 bytes game mode: byte 0 blocks Alt+Tab, byte 4 turns game mode on.
2. `95 00 00 01 P` selects the profile.
3. `B0 P n 3C` for n = 1-13 (the last is `30`): the 768-byte key table. `30 P n 3C` reads it back; the app writes back what it reads.
4. `93 P0 00 20` + a 16-byte tag (NGENUITY's, the same for every profile).
5. `A4 P 00 02 55 N`, then `A5 P<<4|chunk frame len` with 7 chunks per frame in the live-frame color layout, then `A4 P 00 02 AA N`. Static is 1 frame; NGENUITY's Breathing was 56.
6. `A0 P 00 17 09 18 ...` with N at data byte 10, then `95 00 00 01 P`.

`A7 00 00 01 BB` sets hardware brightness (NGENUITY used 0x7C for 49%).

**Glorious receiver (258A:2023, interface 2, 64-byte feature report).** Each command is `00 00 02 LEN CMD CMD data`. CORE's Apply on any setting resends all of them:

| Command | Data |
|---|---|
| `01 01` DPI | `01`, count, then X and Y big-endian per stage |
| `02 01` stage colors | `01`, then RGB per stage |
| `01 02` active stage | `01`, stage |
| `01 00` polling | 1000/Hz |
| `00 08` debounce (length 7) | `01`, ms |
| `02 00` lighting | as OpenRGB's Sinowealth mode report |
| `02 02` brightness | `01` cable or `00` wireless, level 0-255 |
| `03 00` button | `01`, button, `00`, function |

## Idle power saving (added 2026-12-21)

- **Mouse sleep:** `00 00 02 02 00 07` + idle seconds, big-endian. Source: [mxw](https://github.com/korkje/mxw/blob/main/src/config/sleep.rs), which lists 258A:2012 and 258A:2023. Not seen in the CORE recording, the mouse can't report it back, and nobody has confirmed yet that the owner's mouse sleeps on time.
- **Headset auto power-off:** family 8, SET `ac 00 01 MIN`, read back with GET `2c 00 00`. MIN is 0 (never), 5, 15, 30, 45 or 60. Source: [razer-barracuda](https://github.com/leag/razer-barracuda), tested there on 1532:0552. On the owner's headset, 15 minutes was set and read back correctly on 2026-12-21.

## Motherboard lighting (ITE IT5711, 048D:5711)

The owner's Gigabyte Z890 EAGLE WIFI7 PLUS. Other Gigabyte boards use the same chip with other zones, so the app only controls boards listed by name in `support/motherboards.json`. Usage page FF89, usage 00CC, 64-byte feature reports starting with `CC`. The chip answered `CC 60` with "IT5711-GIGABYTE V0.0.34.3" on 2026-12-22. Commands and zone layout come from OpenRGB, which lists this exact board. The owner saw every light turn green on 2026-12-22, so the commands work; the order of red and blue isn't confirmed yet.

| Zone | LED index | Report |
|---|---|---|
| Addressable headers 1-3 | 5, 6, 7 | `CC 25` - `CC 27` |
| 12 V RGB header | 4 | `CC 24` |
| Chipset | 2 | `CC 22` |
| I/O cover | 9 | `CC 91` |

- Zone report: bytes 2-5 are `1 << index` (little endian), byte 11 the effect (1 = static), byte 12 brightness, bytes 14-16 blue, green, red. `CC 28 FF 07` shows what was sent.
- The app only uses the static effect and animates colors itself, on the keyboard's clock.
- Never send `CC 33` (color order), `CC 47` or `CC 5E` (saved state): they write to the chip's flash.
- To see which zone is which, run `cargo test show_motherboard_zones -- --ignored` in `src-tauri`: header 1 red, 2 green, 3 blue, 12 V header yellow, chipset purple, I/O cover white.

## Graphics card light (Gigabyte RTX 3070 Eagle OC)

PCI 10DE:2484, subsystem 1458:404E. The lighting chip sits at I2C address 63 on the card's port 1 and is reached with `NvAPI_I2CWriteEx` and `NvAPI_I2CReadEx` from NVIDIA's driver, without administrator rights. Address and commands come from OpenRGB, which lists this exact card. Every byte is its own transfer, with no register address.

| Command | Meaning |
|---|---|
| `AB 00 00 00`, then read 4 bytes | Identity. This card answered `AB 10 01 02` on 2026-12-22. |
| `88 01 00 63` | Static mode, full brightness |
| `40 RR GG BB` | Color |

- Never send `AA`: it saves to the card.
- The app writes only to this exact PCI ID, only after the identity check, and at most 10 colors a second. Four bytes take about 3 ms.
- To repeat the identity check, run `cargo test card_answers -- --ignored` in `src-tauri`.

## Graphics card fans

- Read through the driver: `nvml.dll` for NVIDIA, `ADL2_New_QueryPMLogData_Get` in `atiadlxx.dll` for AMD (untested). Reading needs no administrator rights.
- NVIDIA only sets a speed for an administrator (`nvmlDeviceSetFanSpeed_v2`). So the app starts itself again as a helper (`--fans <app's process ID> <settings.json>`) after asking Windows. The helper only reads the settings, checks the temperature every second, and hands the fans back to the card when control is turned off, the app ends or a reading fails.
- Whatever is chosen, the fans never go below the card's own minimum. They get at least 40% just above 70°C, rising to 100% at 85°C.
- Reading was checked on the RTX 3070. Setting a speed hasn't been tried on a real card yet: only that the driver refuses without administrator rights.
- Motherboard fans need a driver with full access to the PC, so they aren't supported.

## Other brands

Added on 2026-12-23 from public research, and checked against that research by tests of every packet. **None of it has been tried on a real device yet.** The owner has none of these models.

- Protocol facts come from [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB), [openrazer](https://github.com/openrazer/openrazer), [HeadsetControl](https://github.com/Sapd/HeadsetControl), [libratbag](https://github.com/libratbag/libratbag) and [Solaar](https://github.com/pwr-Solaar/Solaar). The code here is the app's own.
- The app only opens a device whose USB ID is listed (or Logitech's HID++ interface), and only sends colors after its lights are turned on under Lighting.
- No save, profile or firmware command is ever sent, so nothing is saved on the device, except on the graphics cards below.
- A brand's keyboards, mice and headsets are left alone while its own app runs: Synapse, G HUB, iCUE, SteelSeries GG or NGENUITY. OpenRGB and SignalRGB pause all of them. A graphics card is left alone while its maker's app runs, like Zotac FireStorm or EVGA Precision X1. The program names of Palit's, Gainward's, Colorful's, GALAX's and Sapphire's apps are unconfirmed. Only the batteries of Logitech devices are still read then.
- Armoury Crate runs all the time on many PCs, so ASUS keyboards and mice aren't left alone for it. The app only says not to use its RGB page.
- Corsair keyboards and mice from before 2020 have to be put under the app's control to show its colors. Some keyboards then stop typing until each key is mapped again, so the app sends the whole map first (`Mapping` in `peripherals.rs`). A mouse's DPI and side buttons may not work until the app lets go; that's unconfirmed.
- Left out on purpose: SteelSeries Arctis Nova 3 (showing a color also saves it), Razer Kraken Kitty Black Edition (shares its USB ID with a dock), the ASUS mouse with ID 0B05:189E (two models share it), ASUS Claymore (its number pad moves), Corsair K95 RGB PLATINUM SE (might stop typing) and Corsair keyboards with only red lights.
- Graphics cards are found by their exact PCI and subsystem IDs, and their chip has to answer before anything is sent (PNY's can't be asked). NVIDIA cards are reached through `nvapi64.dll` and AMD cards through `atiadlxx.dll`, which come with their drivers.
- Zotac, Manli, PowerColor and Sapphire cards keep every change in their own memory, or aren't known not to, and that memory wears out. So the app sends them a look only when it changed and stayed the same for 1.5 seconds, plus once when it starts or the PC wakes up. The card plays the effect by itself.
- Not supported: memory (RAM) lights and boards whose lights are only on the SMBus. Those need a driver with full access to the PC. Intel cards aren't either.
- The app no longer connects to OpenRGB.
