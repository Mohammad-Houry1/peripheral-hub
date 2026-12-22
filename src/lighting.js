export const swatches = [
  "#FF0000",
  "#FF7A00",
  "#FFD500",
  "#00FF00",
  "#00DDFF",
  "#0000FF",
  "#8B5CF6",
  "#FF009D",
  "#FFFFFF",
  "#B9F77F",
];
export const rgbHex = (c) =>
  "#" + c.map((x) => x.toString(16).padStart(2, "0")).join("");
export const hexRgb = (h) =>
  [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
// Effects the app animates itself; the keyboard only ever receives plain frames.
// color: the effect uses the main color.
export const kbEffectGroups = [
  {
    group: "Steady",
    items: [
      {
        value: "static",
        label: "Static",
        color: true,
        hint: "One color on every key.",
      },
      {
        value: "perkey",
        label: "Per-key",
        color: true,
        hint: "Your base color, plus keys you paint one by one.",
      },
    ],
  },
  {
    group: "Animated",
    items: [
      {
        value: "breathing",
        label: "Breathing",
        color: true,
        hint: "Your color fades in and out.",
      },
      {
        value: "spectrum",
        label: "Spectrum cycle",
        hint: "The whole keyboard fades through every color.",
      },
      {
        value: "wave",
        label: "Rainbow wave",
        hint: "Rainbow colors roll across the keys from left to right.",
      },
      {
        value: "confetti",
        label: "Confetti",
        hint: "Random keys flash random colors.",
      },
      {
        value: "swipe",
        label: "Swipe",
        color: true,
        hint: "A band of your color sweeps across the keys.",
      },
      {
        value: "sun",
        label: "Sun",
        hint: "Warm orange and yellow drift across the keys.",
      },
      {
        value: "twilight",
        label: "Twilight",
        hint: "Purple and blue drift across the keys.",
      },
    ],
  },
  {
    group: "On key press",
    items: [
      {
        value: "fade",
        label: "Fade",
        color: true,
        hint: "Keys light up in your color when pressed, then fade.",
      },
      {
        value: "explosion",
        label: "Explosion",
        color: true,
        hint: "Each key press sends a ring of your color outward.",
      },
      {
        value: "flame",
        label: "Flame",
        hint: "Pressed keys flare yellow and burn down to red.",
      },
    ],
  },
];
export const effect = (v) =>
  kbEffectGroups.flatMap((g) => g.items).find((e) => e.value === v) ||
  kbEffectGroups[0].items[0];
export const effectName = (v) => effect(v).label;
// OpenRGB's Glorious wireless modes. colors = [min, max] colors the effect takes.
export const mouseEffects = [
  { value: "4", label: "Solid", colors: [1, 1] },
  { value: "5", label: "Breathing", colors: [1, 1], speed: true },
  {
    value: "3",
    label: "Breathing, several colors",
    colors: [2, 7],
    speed: true,
  },
  { value: "2", label: "Spectrum cycle", colors: [0, 0], speed: true },
  { value: "1", label: "Rainbow wave", colors: [0, 0], speed: true },
  { value: "8", label: "Wave", colors: [0, 0], speed: true },
  { value: "6", label: "Tail", colors: [0, 0], speed: true },
  { value: "7", label: "Rave", colors: [1, 2], speed: true },
  { value: "0", label: "Off", colors: [0, 0] },
];
// The effect, color, speed and brightness that the keyboard and every synced part show.
export const sharedLook = (c) => ({
  effect: c.kb_effect,
  color: c.color,
  speed: c.kb_speed,
  brightness: c.brightness,
});
export const withShared = (config, { effect, speed, ...part }) => ({
  ...config,
  ...part,
  ...(effect && { kb_effect: effect }),
  ...(speed != null && { kb_speed: speed }),
  rgb_enabled: true,
});
// A motherboard zone shows one color at a time, so it only offers effects that work that way.
export const zoneEffects = [
  { value: "off", label: "Off" },
  ...["static", "breathing", "spectrum", "sun", "twilight"].map((value) => ({
    value,
    label: effectName(value),
  })),
];
export const zoneLabel = (z) =>
  zoneEffects.find((e) => e.value === z.effect).label;
export const withZone = (config, i, part) => ({
  ...config,
  zones: config.zones.map((z, j) => (j === i ? { ...z, ...part } : z)),
});
// The lighting fields a profile stores.
export const lit = ({
  color,
  brightness,
  rgb_enabled,
  kb_effect,
  kb_speed,
  keys,
}) => ({
  color,
  brightness,
  rgb_enabled,
  kb_effect,
  kb_speed,
  keys,
});
// Whether anything shows the active profile's lighting.
export const profileShows = (c) =>
  c.keyboard_rgb ||
  c.sync_mouse ||
  (c.board_rgb && c.zones.some((z) => z.sync)) ||
  (c.gpu_rgb && c.gpu.sync);
