import { Mouse, Keyboard, Headphones } from "lucide-react";
import { defaultZone, profileOf, sharedLook, withShared } from "./lighting";

import headset from "./assets/headset.svg?raw";
import keyboard from "./assets/keyboard.svg?raw";
import mouse from "./assets/mouse.svg?raw";

// What the app controls, by kind. The desktop app says which model it found.
const kinds = {
  mouse: { icon: Mouse, image: mouse, battery: true },
  headset: { icon: Headphones, image: headset, battery: true },
  keyboard: { icon: Keyboard, image: keyboard, battery: false },
  board: {},
  gpu: {},
};
// Everything known about this PC's hardware, by kind, from the models found.
export const describe = (models) =>
  Object.fromEntries(
    Object.entries(kinds).flatMap(([id, kind]) => {
      const model = models[id];
      if (!model?.name) return [];
      const battery = kind.battery && (model.full || model.battery);
      return [[id, { id, ...kind, ...model, battery }]];
    }),
  );
// The parts with lights of their own page: other mice and keyboards are among the other devices.
export const ownLights = ({ mouse, keyboard, ...parts }) => ({
  ...parts,
  ...(mouse?.full && { mouse }),
  ...(keyboard?.full && { keyboard }),
});
export const fanHeat = [40, 50, 60, 70, 80];
export const emptyReading = {
  present: false,
  percent: null,
  cable: null,
  status: "Waiting for hardware scan",
  updated: 0,
};
const defaults = {
  low: 20,
  critical: 10,
  interval: 60,
  quiet: false,
  headset_queries: false,
  keyboard_rgb: false,
  rgb_enabled: true,
  color: "B9F77F",
  brightness: 50,
  startup: false,
  profile: "Main",
  kb_effect: "static",
  kb_speed: 50,
  keys: {},
  sync_mouse: false,
  board_rgb: false,
  // As many as any motherboard has.
  zones: Array.from({ length: 8 }, () => ({ ...defaultZone })),
  gpu_rgb: false,
  gpu: { ...defaultZone },
  lights_off: false,
  mouse: [],
  devices_rgb: false,
  ram_rgb: false,
  device_looks: {},
  shortcuts: {},
  // `curve` has a percentage for each of fanHeat.
  fans: {
    on: false,
    by_heat: true,
    speed: 50,
    curve: [30, 35, 45, 65, 85],
  },
  // Off until the saved settings are in: they decide whether to ask.
  check_updates: false,
};
export const defaultConfig = {
  ...defaults,
  profiles: [{ name: "Main", ...profileOf(defaults) }],
};
// The settings with the shared look back at its defaults.
export const withDefaultLook = (config) =>
  withShared(config, sharedLook(defaultConfig));
// ANSI Alloy Origins Core as [label, LED value, width in key units, screen-reader name]; a bare number is a gap.
// LED values follow OpenRGB's hyperx_core_default_values.
export const keyboardRows = [
  [
    ["Esc", 0],
    1,
    ["F1", 1],
    ["F2", 2],
    ["F3", 3],
    ["F4", 4],
    0.5,
    ["F5", 5],
    ["F6", 6],
    ["F7", 7],
    ["F8", 48],
    0.5,
    ["F9", 49],
    ["F10", 50],
    ["F11", 51],
    ["F12", 52],
    0.25,
    ["PrtSc", 53],
    ["ScrLk", 54],
    ["Pause", 55],
  ],
  [
    ["`", 8],
    ["1", 9],
    ["2", 10],
    ["3", 11],
    ["4", 12],
    ["5", 13],
    ["6", 14],
    ["7", 15],
    ["8", 16],
    ["9", 56],
    ["0", 57],
    ["-", 58],
    ["=", 59],
    ["Backspace", 60, 2],
    0.25,
    ["Ins", 61],
    ["Home", 62],
    ["PgUp", 63],
  ],
  [
    ["Tab", 17, 1.5],
    ["Q", 18],
    ["W", 19],
    ["E", 20],
    ["R", 21],
    ["T", 22],
    ["Y", 23],
    ["U", 24],
    ["I", 64],
    ["O", 65],
    ["P", 66],
    ["[", 67],
    ["]", 68],
    ["\\", 69, 1.5],
    0.25,
    ["Del", 70],
    ["End", 71],
    ["PgDn", 72],
  ],
  [
    ["Caps", 25, 1.75],
    ["A", 26],
    ["S", 27],
    ["D", 28],
    ["F", 29],
    ["G", 30],
    ["H", 31],
    ["J", 32],
    ["K", 73],
    ["L", 74],
    [";", 75],
    ["'", 76],
    ["Enter", 78, 2.25],
  ],
  [
    ["Shift", 33, 2.25, "Left Shift"],
    ["Z", 35],
    ["X", 36],
    ["C", 37],
    ["V", 38],
    ["B", 39],
    ["N", 40],
    ["M", 79],
    [",", 80],
    [".", 81],
    ["/", 82],
    ["Shift", 84, 2.75, "Right Shift"],
    1.25,
    ["↑", 85, 1, "Up"],
  ],
  [
    ["Ctrl", 41, 1.25, "Left Ctrl"],
    ["Win", 42, 1.25],
    ["Alt", 43, 1.25, "Left Alt"],
    ["Space", 45, 6.25],
    ["Alt", 86, 1.25, "Right Alt"],
    ["Fn", 87, 1.25],
    ["Menu", 88, 1.25],
    ["Ctrl", 89, 1.25, "Right Ctrl"],
    0.25,
    ["←", 90, 1, "Left"],
    ["↓", 91, 1, "Down"],
    ["→", 92, 1, "Right"],
  ],
];
