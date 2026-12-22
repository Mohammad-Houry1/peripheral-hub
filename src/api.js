import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { defaultConfig, emptyReading } from "./devices";
import hardware from "./hardware.json";
export const desktop = isTauri();
const now = () => Math.floor(Date.now() / 1000);
const demo = {
  config: { ...defaultConfig },
  snapshot: {
    mouse: {
      model: hardware.mouse[0].name,
      present: true,
      percent: 72,
      cable: false,
      status: "Wireless response",
      updated: now(),
    },
    headset: {
      model: hardware.headset[0].name,
      present: true,
      percent: 38,
      cable: false,
      status: "Passive battery report",
      updated: now(),
    },
    keyboard: {
      ...emptyReading,
      present: true,
      status: "Wired USB • no battery",
      model: hardware.keyboard[0].name,
    },
    board: {
      ...emptyReading,
      present: true,
      status: "On",
      model: hardware.board[0].name,
    },
    gpu: {
      ...emptyReading,
      present: true,
      status: "On",
      model: hardware.gpu[0].name,
    },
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
    demo.config = copy(config);
    notify();
    return copy(config);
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
  // `actions` is a list like [{ Polling: 500 }, { Debounce: 8 }], written in one go.
  mouseWrite: (actions) =>
    desktop
      ? invoke("write_mouse", { actions, confirmed: true })
      : Promise.resolve(
          previewResult(
            "Mouse settings",
            "Preview only — no hardware command sent.",
          ),
        ),
  headsetStandby: (minutes) =>
    desktop
      ? invoke("set_headset_standby", { minutes, confirmed: true })
      : Promise.resolve(
          previewResult(
            "Headset settings",
            "Preview only — no hardware command sent.",
          ),
        ),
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
  inventory: () =>
    desktop
      ? invoke("hardware_inventory")
      : Promise.resolve([
          {
            vid: "258A",
            pid: "2023",
            interface: 2,
            usage_page: "FF01",
            feature_report_length: 65,
          },
          {
            vid: "1532",
            pid: "0552",
            interface: 3,
            usage_page: "FF00",
            input_report_length: 64,
            output_report_length: 64,
          },
          {
            vid: "03F0",
            pid: "098F",
            interface: 2,
            usage_page: "FF13",
            output_report_length: 65,
          },
        ]),
  test: () =>
    desktop
      ? invoke("test_notification")
      : Promise.resolve(
          addNotice("Peripheral Hub", "Preview notification test."),
        ),
  sound: () =>
    desktop
      ? invoke("open_sound")
      : Promise.reject(
          new Error(
            "Windows Sound Settings are available in the desktop version.",
          ),
        ),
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
