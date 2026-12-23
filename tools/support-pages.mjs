// Writes docs/supported/ from the lists in support/ that the app itself reads: npm run support
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";

const root = new URL("../", import.meta.url);
const read = (name) =>
  JSON.parse(readFileSync(new URL(`support/${name}.json`, root), "utf8"));

const byName = (a, b) =>
  a.localeCompare(b, "en", { numeric: true, sensitivity: "base" });
const group = (list, key) => {
  const groups = {};
  for (const item of list) (groups[key(item)] ??= []).push(item);
  return groups;
};
const sorted = (groups) =>
  Object.entries(groups).sort(([a], [b]) => byName(a, b));
const anchor = (title) =>
  title
    .toLowerCase()
    .replace(/[^a-z0-9 -]/g, "")
    .replaceAll(" ", "-");
const named = (d) => (d.tested ? `${d.name} ✅` : d.name);
const table = (head, rows) =>
  [head, head.map(() => "---"), ...rows]
    .map((row) => `| ${row.join(" | ")} |`)
    .join("\n");
// One row per model: the cable and the receiver can be separate entries.
const models = (list) =>
  sorted(group(list, (d) => d.name)).map(([, same]) => ({
    ...Object.assign({}, ...same),
    connection: [
      ...new Set(same.flatMap((d) => (d.connection ? [d.connection] : []))),
    ].join(", "),
    light: same.find((d) => d.light)?.light,
    battery: same.find((d) => d.battery)?.battery,
    tune: same.find((d) => d.tune)?.tune,
    tested: same.some((d) => d.tested),
  }));
const count = (n, one) => `${n} ${one}${n === 1 ? "" : "s"}`;

const untested = `✅ means someone has tried it on the real thing. The others use commands known from public research on that exact model, but nobody has confirmed them with this app yet. If you have one, please [say how it went](https://github.com/Mohammad-Houry1/peripheral-hub/issues).`;
const generated =
  "<!-- Made by tools/support-pages.mjs from support/. Change the lists there, not this page. -->";
const back = "[← All supported hardware](README.md)";

const boards = read("motherboards");
const cards = read("graphics-cards");
const pages = {};

// The sockets people know, newest first, then workstation ones.
const sockets = {
  AM5: "AMD Ryzen 7000 and newer",
  AM4: "AMD Ryzen 1000 to 5000",
  "LGA 1851": "Intel Core Ultra 200",
  "LGA 1700": "Intel Core 12th to 14th gen",
  "LGA 1200": "Intel Core 10th and 11th gen",
  "LGA 1151": "Intel Core 6th to 9th gen",
};
const rest = Object.keys(group(boards, (b) => b.socket))
  .filter((s) => !(s in sockets))
  .sort(byName);
const zones = (b) => b.zones.map(([name]) => name).join(", ");
const chipTells = {
  ASUS: 'Every ASUS board with a USB Aura lighting chip (most RGB boards since about 2019). Look for "Aura" on the board\'s page.',
  ASRock:
    'Every ASRock board with a USB Polychrome lighting chip (most RGB boards since about 2020). Look for "Polychrome" on the board\'s page.',
};
const boardSection = (socket, about) => {
  const here = boards.filter((b) => b.socket === socket);
  const brands = sorted(group(here, (b) => b.brand)).map(
    ([brand, list]) =>
      `### ${brand} ${socket}\n\n<details>\n<summary>${count(models(list).length, "model")}</summary>\n\n${table(
        ["Model", "Lights you can set"],
        models(list).map((b) => [named(b), zones(b)]),
      )}\n\n</details>`,
  );
  const title = about ? `${socket}: ${about}` : socket;
  return `## ${title}\n\n${brands.join("\n\n")}`;
};
const all = [...Object.entries(sockets), ...rest.map((s) => [s, ""])];
pages.motherboards = `# Supported motherboards

${back}

The app sets the board's own lights and whatever is plugged into its RGB headers. Pick your CPU socket:

${table(
  ["Socket", "For", "Gigabyte", "MSI", "ASUS and ASRock"],
  all.map(([s, about]) => {
    const n = (brand) =>
      models(boards.filter((b) => b.socket === s && b.brand === brand))
        .length || "–";
    const title = about ? `${s}: ${about}` : s;
    return [
      `[${s}](#${anchor(title)})`,
      about || "Workstations",
      n("Gigabyte"),
      n("MSI"),
      "[Found by their chip](#asus-and-asrock)",
    ];
  }),
)}

## ASUS and ASRock

These boards tell the app which lights they have, so there is no list of models and new ones work too, on any socket:

- **ASUS:** ${chipTells.ASUS}
- **ASRock:** ${chipTells.ASRock}

None has been tested with this app yet. Boards whose lights hang on another bus (most from before 2019) aren't supported: reaching it needs a driver with full access to the PC.

## Gigabyte and MSI

These are listed one by one, because the chip doesn't say which light is which. ${untested}

${all.map(([s, about]) => boardSection(s, about)).join("\n\n")}
`;

// GTX 1080 is of the 10 series, RTX 5090 of the 50 series, RX 580 of the 500 and RX 9070 of the 9000.
const series = ({ name }) => {
  const [, kind, n] = name.match(/\b(RTX|GTX) (\d+)\d{2}\b/) ?? [];
  if (kind) return `${kind} ${n} series`;
  const [, amd] = name.match(/\bRX ?(\d+)/) ?? [];
  return amd ? `RX ${amd[0].padEnd(amd.length, "0")} series` : "RX Vega";
};
// The brands whose cards keep every change; see `saves` in src-tauri/src/gpu/chips.rs.
const keeps = /^(manli|red_devil|sapphire|zotac)/;
const keepers = sorted(
  group(
    cards.filter((c) => keeps.test(c.chip)),
    (c) => c.brand,
  ),
).map(([brand]) => brand);
pages["graphics-cards"] = `# Supported graphics cards

${back}

NVIDIA and AMD cards, with one color for the whole card. Not every card of a series is here: the light sits at a different place on each model, so the app only touches exact matches.

${sorted(group(cards, (c) => c.brand))
  .map(([brand, l]) => `[${brand}](#${anchor(brand)}) (${models(l).length})`)
  .join(" · ")}

${untested}

**${new Intl.ListFormat("en").format(keepers)}** cards keep every change in their own memory, or may do so. To spare it, the app only sends them a new look when you pick one, and the card plays it by itself: a steady color, color cycle or, except on Sapphire, breathing. They don't move in step with your keyboard.

${sorted(group(cards, (c) => c.brand))
  .map(
    ([brand, list]) =>
      `## ${brand}\n\n${table(
        ["Series", "Models"],
        sorted(group(models(list), series)).map(([name, l]) => [
          name,
          l.map(named).join("<br>"),
        ]),
      )}`,
  )
  .join("\n\n")}
`;

// What the ones with their own page can do.
const full = {
  mice: "lights, battery, DPI, polling rate and more",
  headsets: "battery, volume, sounds and equalizer",
  keyboards: "lights per key, saving to the keyboard",
};
const logitech = `Logitech devices tell the app what they are and what they can do, so models that are not listed here can work too. The listed ones are known to answer.`;
// Keyboards on one maker's boards, which take a single live color; see src-tauri/src/devices/royuan.rs.
const royuan = (list) => {
  const same = list.filter((d) => d.light === "royuan");
  const brands = sorted(group(same, (d) => d.brand)).map(([brand]) => brand);
  return `**${new Intl.ListFormat("en").format(brands)}** keyboards on this page show one color at a time for the whole keyboard, and only over the USB cable. A color for each key would be written to their memory every time. Some of these names were also used for older versions that don't work: the app asks the keyboard which one it is, and only lights those it knows.`;
};
const titles = {
  accessories: "mousepads and accessories",
  cooling: "fans, coolers and light hubs",
};
const keepsLook =
  "keep every change in their own memory. To spare it, the app only sends them a new look when you pick one, and they play it by themselves: a steady color, breathing or color cycle. They keep the last look when you turn the app's lights off.";
// The names of a headset's settings in the app; see src/pages/Device/components/HeadsetSettings.jsx.
const can = {
  noise: "noise cancelling and transparency",
  noise_level: "noise cancelling strength",
  transparency: "transparency level",
  preset: "built-in sounds",
  dnd: "do not disturb",
  sidetone: "own voice",
  mic: "microphone volume",
  mic_noise: "microphone noise reduction",
  mute_light: "mute light",
  eq: "equalizer",
  limiter: "volume limiter",
  voice: "voice prompts",
  bluetooth: "Bluetooth at start",
  calls: "sound during calls",
  off: "auto power-off",
};
const audio = (d) => {
  if (d.battery === "logitech" || d.light === "logitech")
    return "The headset says which";
  return (d.can ?? []).map((c) => can[c]).join(", ") || "–";
};
// What the app can set on a mouse or keyboard; see src-tauri/src/tuning.rs.
const tuned = ({ brand, tune, full }, keyboard) => {
  if (full) return "On its own page";
  if (brand === "Logitech" && !keyboard) return "The mouse says which";
  const { razer, asus, steel, via, royuan } = tune ?? {};
  const has = {
    DPI: razer?.stages || razer?.dpi || asus?.dpi || steel?.dpi,
    "polling rate": razer?.polling || asus || steel || royuan,
    buttons: (asus && asus.buttons?.length !== 0) || steel?.buttons,
    keys: via,
    debounce: asus,
    "angle snapping": asus,
    sleep: razer?.sleep,
  };
  const names = Object.keys(has).filter((k) => has[k]);
  return names.join(", ") || "–";
};
const notes = {
  headsets: `The app shows only the settings in the last column, on the headset's own page. "Own voice" plays your microphone in the headset (sidetone). Logitech headsets say themselves whether they have own voice, an equalizer and auto power-off.

Noise cancelling can only be changed on models with a known command for it. The Arctis Nova Pro Wireless has noise cancelling too, but only its own button is known to change it. For the Arctis Nova 3P, Nova 5 and new-firmware Nova 7, public sources disagree on how to set the equalizer, so the app leaves it alone.

Not every setting of these headsets is publicly known, so the maker's app may still offer more. The **Razer BlackShark V3** only shows its battery level once the headset sends it, because asking for it can cut its wireless connection. The **HyperX Cloud Alpha S** plays its equalizer only with 7.1 on and forgets it when unplugged. Own voice on the **Corsair HS80 RGB** and everything on the **Razer Kraken V3 Pro** depend on what Windows shows of them, and the app hides what it can't find.`,
  cooling:
    "The app sets the lights of what is plugged into these hubs, not how fast the fans turn. Fans plugged into the motherboard's RGB headers are lit by the [motherboard](motherboards.md) instead.\n\nCorsair's Commander Core and iCUE LINK hubs aren't supported: an app that takes over their lights also takes over the fans and the pump. Lian Li's first two hubs work with one firmware each, and the app checks which one a hub has.",
  keyboards: `**Keychron** keyboards show one color at a time for the whole keyboard, over the USB cable. Each says whether it can, so versions with only white lights are left alone. Where the last column says so, you can change what each key does on the layer Windows uses. The keyboard keeps that.\n\nThe **polling rate** can be set on boards made for more than 1000 Hz, if their firmware is new enough. The app asks the keyboard. A "–" means that no safe way to set that model is publicly known.\n\n**Redragon, Tecware, Warrior, Womier and EVision** keyboards ${keepsLook} Many other brands sell keyboards with the same USB ID, so yours may show up under one of these names and work too.`,
  mice: `**Redragon** mice ${keepsLook} The app sets the lights of the mouse's first profile.\n\nThe last column says what the app can set on the mouse's own page, besides lights. **Logitech** mice say themselves what they have: gaming mice take up to five DPI stages, the polling rate and what each button does, and office mice take one DPI, which they forget when they're turned off. **SteelSeries** mice can't report their settings, so the page shows the last ones you set there.\n\nA "–" means that no safe way to set that model is publicly known, so its settings stay in the maker's app. That goes for all Corsair mice: outside iCUE they only take DPI and buttons while a program keeps running them.`,
};
for (const file of [
  "mice",
  "keyboards",
  "headsets",
  "accessories",
  "cooling",
]) {
  const plain = file in titles;
  const list = read(file).filter(
    (d) => file !== "keyboards" || d.light || d.full,
  );
  const brands = sorted(group(list, (d) => d.brand));
  pages[file] = `# Supported ${titles[file] ?? file}

${back}

${brands.map(([brand, l]) => `[${brand}](#${anchor(brand)}) (${models(l).length})`).join(" · ")}

${untested}

${file === "keyboards" ? `Batteries of wireless keyboards aren't read yet.\n\n${royuan(list)}\n\n` : ""}${notes[file] ? `${notes[file]}\n\n` : ""}${brands
    .map(
      ([brand, l]) =>
        `## ${brand}\n\n${brand === "Logitech" ? `${logitech}\n\n` : ""}${table(
          plain
            ? ["Model", "Connection"]
            : [
                "Model",
                "Lights",
                ...(file === "keyboards" ? [] : ["Battery"]),
                "Settings",
              ],
          models(l).map((d) =>
            plain
              ? [named(d), d.connection]
              : [
                  named(d),
                  d.light || (d.full && file !== "headsets") ? "Yes" : "–",
                  ...(file === "keyboards"
                    ? []
                    : [d.battery || d.full ? "Yes" : "–"]),
                  file === "headsets"
                    ? audio(d)
                    : tuned(d, file === "keyboards"),
                ],
          ),
        )}`,
    )
    .join("\n\n")}
`.replace(
    "\n\n## ",
    `\n\n${
      models(list).some((d) => d.full)
        ? `With their own page of settings: ${models(list)
            .filter((d) => d.full)
            .map((d) => `**${d.brand} ${d.name}** (${full[file]})`)
            .join(", ")}.\n\n`
        : ""
    }## `,
  );
}

pages.ram = `# Supported RAM

${back}

Lights on memory sticks are an extra that is off until you turn it on. The app finds out which kit you have, and never touches sticks of other makers.

${table(
  ["Brand", "Lines", "Notes"],
  [
    [
      "Corsair",
      "Vengeance RGB PRO, PRO SL, RS, SHUGO and DDR5, Dominator Platinum and Titanium RGB",
      "Older sticks (Vengeance RGB and those with old firmware) keep each look, see below",
    ],
    [
      "Kingston",
      "FURY Beast RGB and Renegade RGB, DDR4 and DDR5",
      "Animated effects move slowly",
    ],
    [
      "HyperX",
      "Fury RGB and Predator RGB, DDR4",
      "Keep each look, see below. Turn it on only if your kit has lights: its chip can't say what it is",
    ],
    [
      "G.Skill, XPG, TEAMGROUP, GeIL",
      "RGB kits with ENE's light chip, like most Trident Z",
      "The chip says how many lights it has",
    ],
  ],
)}

None has been tested with this app yet. If you have one, please [say how it went](https://github.com/Mohammad-Houry1/peripheral-hub/issues).

## What it takes

1. **The PawnIO driver.** Only a driver can reach the memory. It's free: [pawnio.eu](https://pawnio.eu/). **FACEIT's anti-cheat blocks it, so don't install it if you play there.**
2. **Your OK.** Windows asks for administrator permission each time the app starts lighting the memory.
3. **An Intel or AMD desktop board.** Boards for Intel's X299 aren't supported.

Close the maker's app first (iCUE, FURY CTRL, NGENUITY, Trident Z Lighting Control, XPG PRIME), and don't light the RAM with your motherboard's app at the same time.

## Sticks that keep each look

HyperX kits and older Corsair sticks save the look you pick, or may do so. The app only sends them one when it changed, and they play it by themselves: a steady color, breathing or color cycle. The first Vengeance RGB sticks only show steady colors. Nothing is saved on the other kits.
`;

const total = (file) => models(read(file)).length;
const brandsOf = (file) =>
  [...new Set(read(file).map((d) => d.brand))].sort(byName).join(", ");
pages.README = `# Supported hardware

What Peripheral Hub works with. The app shows only what it finds in your PC.

${table(
  ["", "Models", "Brands", "What works"],
  [
    [
      "[Motherboards](motherboards.md)",
      `${boards.length}, plus ASUS and ASRock boards`,
      "ASRock, ASUS, Gigabyte, MSI",
      "Lights and RGB headers",
    ],
    [
      "[Graphics cards](graphics-cards.md)",
      total("graphics-cards"),
      brandsOf("graphics-cards"),
      "Lights",
    ],
    [
      "[Keyboards](keyboards.md)",
      total("keyboards"),
      brandsOf("keyboards"),
      "Lights, polling rate or keys on some",
    ],
    [
      "[Mice](mice.md)",
      total("mice"),
      brandsOf("mice"),
      "Lights, battery, DPI, polling rate and buttons on many",
    ],
    [
      "[Headsets](headsets.md)",
      total("headsets"),
      brandsOf("headsets"),
      "Battery, settings like noise cancelling and equalizer, some lights",
    ],
    [
      "[Mousepads and accessories](accessories.md)",
      total("accessories"),
      brandsOf("accessories"),
      "Lights",
    ],
    [
      "[Fans, coolers and light hubs](cooling.md)",
      total("cooling"),
      brandsOf("cooling"),
      "Lights",
    ],
    [
      "[RAM](ram.md)",
      "By product line",
      "Corsair, G.Skill, GeIL, HyperX, Kingston, TEAMGROUP, XPG",
      "Lights, with an extra driver",
    ],
  ],
)}

## Good to know

- Only the models marked ✅ have been tried on real hardware. The rest are new.
- Lights are off by default: turn each kind on in the app under Lighting.
- Close the maker's own app (iCUE, Synapse, G HUB, SteelSeries GG, NGENUITY, Armoury Crate, MSI Center…). Two programs sending colors to one device fight each other, so Peripheral Hub pauses that brand's devices while its app runs. Armoury Crate is the exception, because it runs all the time: just don't use its RGB page.
- Colors are only shown, not saved on the device. Its own lighting comes back when the app closes, or after replugging. Some [graphics cards](graphics-cards.md), [keyboards](keyboards.md), [mice](mice.md) and [RAM](ram.md) are the exception, and their pages say so.
- Not here? [Ask for it](https://github.com/Mohammad-Houry1/peripheral-hub/issues), or [add it yourself](../../HARDWARE.md#adding-a-device).
`;

mkdirSync(new URL("docs/supported/", root), { recursive: true });
for (const [name, text] of Object.entries(pages))
  writeFileSync(
    new URL(`docs/supported/${name}.md`, root),
    text.replace("\n", `\n\n${generated}\n`),
  );
