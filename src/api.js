import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { defaultConfig, emptyReading } from "./devices";
import { profileOf } from "./lighting";
import { version } from "../package.json";
import { same } from "./sent";
export const desktop = isTauri();
const now = () => Math.floor(Date.now() / 1000);
const models = {
  mouse: {
    brand: "Glorious",
    name: "Model D Wireless",
    connection: "2.4 GHz / USB",
    full: true,
  },
  headset: {
    brand: "Razer",
    name: "Barracuda X",
    connection: "2.4 GHz receiver",
    hours: 50,
    full: true,
  },
  keyboard: {
    brand: "HyperX",
    name: "Alloy Origins Core",
    connection: "Wired USB-C",
    full: true,
  },
  board: {
    brand: "Gigabyte",
    name: "Z890 EAGLE WIFI7 PLUS",
    zones: [
      "Addressable header 1",
      "Addressable header 2",
      "Addressable header 3",
      "RGB strip header",
      "Chipset",
      "I/O cover",
    ],
  },
  gpu: { brand: "Gigabyte", name: "RTX 3070 Eagle OC" },
};
// Devices without a page of their own, while the app lights them or not.
const demoDevices = (on) => [
  { name: "Corsair M65 RGB ULTRA", leds: 3, status: on ? "On" : "Off" },
  {
    name: "ASUS ROG Strix Scope",
    leds: 108,
    status: on ? "On. Armoury Crate is running: don't use its RGB page" : "Off",
  },
  {
    name: "SteelSeries Rival 3",
    leds: 4,
    status: on ? "Paused: SteelSeries GG is running" : "Off",
  },
];
const demo = {
  config: { ...defaultConfig, check_updates: true },
  snapshot: {
    mouse: {
      model: models.mouse,
      present: true,
      percent: 72,
      cable: false,
      status: "Wireless response",
      updated: now(),
    },
    headset: {
      model: models.headset,
      present: true,
      controls: [
        {
          id: "preset",
          options: [0, 7, 8, 9, 255],
          names: ["Flat", "Game", "Music", "Movie", "Custom"],
          bands: [],
          value: [7],
        },
        {
          id: "eq",
          options: [-10, -8, -6, -4, -2, 0, 2, 4, 6, 8, 10],
          bands: [31, 63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000],
          value: [],
        },
        { id: "dnd", options: [0, 1], bands: [], value: [0] },
        { id: "off", options: [0, 5, 15, 30, 45, 60], bands: [], value: [15] },
      ],
      percent: 38,
      cable: false,
      status: "Passive battery report",
      updated: now(),
    },
    keyboard: {
      ...emptyReading,
      present: true,
      status: "Wired USB • no battery",
      model: models.keyboard,
    },
    board: {
      ...emptyReading,
      present: true,
      status: "On",
      model: models.board,
    },
    gpu: {
      ...emptyReading,
      present: true,
      status: "On",
      model: models.gpu,
    },
    devices: demoDevices(false),
    message: "Demo hardware data",
    mouse_est: 14.5,
    headset_est: 7.2,
  },
  notices: [
    {
      time: now() - 240,
      title: "Glorious Model D",
      body: "18% left. Find the cable soon.",
      kind: "battery",
    },
    {
      time: now() - 1600,
      title: "Mouse settings",
      body: "Sent.",
      kind: "info",
    },
    {
      time: now() - 3800,
      title: "Razer Barracuda X",
      body: "Lost track of it. Check the USB connection.",
      kind: "warning",
    },
  ],
};
// Whether the preview pretends to control the fans.
let demoFans = false;
let demoRam = false;
// Settings of other brands' mice and keyboards; see tuning.rs. 256 and up are keys.
const demoTuning = {
  mouse: {
    dpi: {
      stages: [400, 800, 1600],
      active: 1,
      count: [1, 5],
      least: 100,
      most: 30000,
      step: 50,
      start: [400, 800, 1600],
    },
    knobs: [
      { id: "polling", options: [125, 500, 1000], value: 1000, start: 1000 },
      { id: "sleep", options: [1, 5, 10, 15], value: 5, start: 5 },
    ],
    buttons: [
      { id: 0, name: "Left button", does: 1, start: 1 },
      { id: 1, name: "Back button", does: 4, start: 4 },
      { id: 2, name: "DPI button", does: 6, start: 6 },
    ],
    does: [0, 1, 2, 3, 4, 5, 6, 7, 8, 260, 261],
    silent: false,
    note: "",
  },
  keyboard: {
    dpi: null,
    knobs: [],
    buttons: [
      { id: 0, name: "", does: 313, start: 313 },
      { id: 1, name: "", does: 260, start: 260 },
    ],
    does: [0, 260, 313, 480],
    silent: false,
    note: "",
  },
};
const demoCard = () => ({
  name: "NVIDIA GeForce RTX 3070",
  heat: 49,
  fans: [
    { percent: 52, rpm: 1270 },
    { percent: 0, rpm: 0 },
  ],
  manual: demoFans,
  lowest: 30,
});
const copy = (x) => JSON.parse(JSON.stringify(x));
function addNotice(title, body) {
  demo.notices.unshift({ time: now(), title, body, kind: "info" });
  window.dispatchEvent(new Event("hub-preview-changed"));
}
function previewResult(title, body) {
  addNotice(title, body);
  window.dispatchEvent(
    new CustomEvent("hub-preview-result", {
      detail: { title, text: `${title}: ${body}`, error: false },
    }),
  );
}
const notify = () => window.dispatchEvent(new Event("hub-preview-changed"));
export const api = {
  dashboard: () =>
    desktop ? invoke("dashboard") : Promise.resolve(copy(demo)),
  save: async (config, confirmed = false) => {
    if (desktop) return invoke("save_settings", { config, confirmed });
    const before = demo.config.mouse;
    // The active profile holds the live values, as in the desktop app.
    demo.config = copy({
      ...config,
      profiles: config.profiles.map((p) =>
        p.name === config.profile ? { ...p, ...profileOf(config) } : p,
      ),
    });
    demo.snapshot.devices = demoDevices(config.devices_rgb);
    const sent = config.mouse.filter((a) => !before.some((b) => same(a, b)));
    if (sent.length)
      previewResult(
        "Mouse settings",
        `Preview only, nothing sent: ${sent.flatMap(Object.keys).join(", ")}`,
      );
    notify();
    return copy(demo.config);
  },
  refresh: () =>
    desktop
      ? invoke("refresh_devices")
      : Promise.resolve(
          addNotice(
            "Hardware refresh",
            "Preview refresh completed (simulated).",
          ),
        ),
  // Changed mouse settings go out when they're saved; this sends all of them again.
  mouseResend: () =>
    desktop
      ? invoke("resend_mouse")
      : Promise.resolve(
          previewResult(
            "Mouse settings",
            "Preview only, nothing sent: everything",
          ),
        ),
  // `value` has one number, or one for each band of the equalizer; see audio.rs.
  headsetSet: async (setting, value) => {
    if (desktop)
      return invoke("set_headset", { setting, value, confirmed: true });
    const c = demo.snapshot.headset.controls.find((c) => c.id === setting);
    c.value = value;
    previewResult("Headset settings", "Preview only, nothing sent.");
  },
  // What is set on another brand's mouse or keyboard, after `change` if there is one.
  tune: async (keyboard, change) => {
    if (desktop)
      return invoke("tune", { keyboard, change, confirmed: !!change });
    const now = demoTuning[keyboard ? "keyboard" : "mouse"];
    if (change?.dpi) [now.dpi.stages, now.dpi.active] = change.dpi;
    for (const [id, v] of change?.knobs ?? [])
      now.knobs.find((k) => k.id === id).value = v;
    for (const [id, does] of change?.buttons ?? [])
      now.buttons.find((b) => b.id === id).does = does;
    return copy(now);
  },
  saveKeyboard: (profile, gameMode, blockAltTab) =>
    desktop
      ? invoke("save_keyboard", {
          profile,
          gameMode,
          blockAltTab,
          confirmed: true,
        })
      : Promise.resolve(
          previewResult(
            "Keyboard profile",
            "Preview only — no hardware command sent.",
          ),
        ),
  history: () =>
    desktop
      ? invoke("battery_history")
      : Promise.resolve(
          Array.from({ length: 300 }, (_, i) => i)
            .filter((i) => i % 48 > 14) // off overnight
            .flatMap((i) =>
              [
                ["mouse", 100 - (i % 96) * 0.8],
                ["headset", 90 - (i % 130) * 0.5],
              ].map(([device, percent]) => ({
                time: now() - (299 - i) * 1800,
                device,
                percent: Math.round(percent),
                cable: false,
              })),
            ),
        ),
  report: () =>
    desktop
      ? invoke("hardware_report")
      : Promise.resolve(`Peripheral Hub ${version}, browser preview

Motherboard: Gigabyte Technology Co., Ltd. Z890 EAGLE WIFI7 PLUS: Gigabyte Z890 EAGLE WIFI7 PLUS

Graphics cards
NVIDIA GeForce RTX 3070, 10DE:2484, 1458:404E: Gigabyte RTX 3070 Eagle OC

USB devices
258A:2023 Model D Wireless: Glorious Model D Wireless
  interface 2, page FFFF, usage 0000, sizes 0/0/65
`),
  // { cards: [{ name, heat, fans: [{ percent, rpm }], manual, lowest }], running }
  fans: () =>
    desktop
      ? invoke("fans")
      : Promise.resolve({ cards: [demoCard()], running: demoFans }),
  // Windows asks for permission first, so this can take a while.
  startFans: async () => {
    if (desktop) return invoke("start_fans");
    demoFans = true;
  },
  // { name, driver, running, app } or null. `driver`: PawnIO is installed. `app`: what's in the way.
  memory: () =>
    desktop
      ? invoke("memory")
      : Promise.resolve(
          demo.snapshot.board.present
            ? {
                name: "Kingston KF556C40-16",
                driver: true,
                running: demoRam,
                app: null,
              }
            : null,
        ),
  startMemory: async () => {
    if (desktop) return invoke("start_memory");
    demoRam = true;
  },
  test: () =>
    desktop
      ? invoke("test_notification")
      : Promise.resolve(
          addNotice("Peripheral Hub", "Preview notification test."),
        ),
  // "sound", "download", "supported" or "pawnio".
  open: (page) =>
    desktop
      ? invoke("open_page", { page })
      : Promise.reject(
          new Error("Opening this is available in the desktop version."),
        ),
  // The newest release's tag on GitHub, like "v0.4.0".
  latest: () =>
    desktop
      ? fetch(
          "https://api.github.com/repos/Mohammad-Houry1/peripheral-hub/releases/latest",
        )
          .then((r) => r.json())
          .then((r) => r.tag_name)
      : Promise.resolve(`v${version}`),
  // False if you close the save window.
  backup: async () => {
    if (desktop) return invoke("save_backup");
    const backup = { app: "Peripheral Hub", version, settings: demo.config };
    const link = document.createElement("a");
    link.href = URL.createObjectURL(new Blob([JSON.stringify(backup)]));
    link.download = "peripheral-hub-backup.json";
    link.click();
    URL.revokeObjectURL(link.href);
  },
  close: () =>
    desktop
      ? invoke("close_dashboard")
      : Promise.reject(
          new Error("Tray controls are available in the desktop version."),
        ),
  quit: () =>
    desktop
      ? invoke("quit")
      : Promise.reject(new Error("Exit is available in the desktop version.")),
  // onChange: state changed. onResult({ title, text, error }): how a hardware command turned out.
  subscribe: (onChange, onResult) => {
    if (desktop) {
      const offs = [
        listen("hub-changed", onChange),
        listen("hub-result", (e) => onResult(e.payload)),
      ];
      return () => offs.forEach((off) => off.then((stop) => stop()));
    }
    const result = (e) => onResult(e.detail);
    window.addEventListener("hub-preview-changed", onChange);
    window.addEventListener("hub-preview-result", result);
    return () => {
      window.removeEventListener("hub-preview-changed", onChange);
      window.removeEventListener("hub-preview-result", result);
    };
  },
};
