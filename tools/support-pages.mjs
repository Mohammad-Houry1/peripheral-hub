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
    light: same.some((d) => d.light),
    battery: same.some((d) => d.battery),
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
  headsets: "battery, auto power-off",
  keyboards: "lights per key, saving to the keyboard",
};
const logitech = `Logitech devices tell the app what they are and what they can do, so models that are not listed here can work too. The listed ones are known to answer.`;
for (const file of ["mice", "keyboards", "headsets"]) {
  const list = read(file).filter(
    (d) => file !== "keyboards" || d.light || d.full,
  );
  const brands = sorted(group(list, (d) => d.brand));
  pages[file] = `# Supported ${file}

${back}

${brands.map(([brand, l]) => `[${brand}](#${anchor(brand)}) (${models(l).length})`).join(" · ")}

${untested}

${file === "keyboards" ? "Batteries of wireless keyboards aren't read yet.\n\n" : ""}${brands
    .map(
      ([brand, l]) =>
        `## ${brand}\n\n${brand === "Logitech" ? `${logitech}\n\n` : ""}${table(
          ["Model", "Lights", ...(file === "keyboards" ? [] : ["Battery"])],
          models(l).map((d) => [
            named(d),
            d.light || (d.full && file !== "headsets") ? "Yes" : "–",
            ...(file === "keyboards"
              ? []
              : [d.battery || d.full ? "Yes" : "–"]),
          ]),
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
      "Lights",
    ],
    ["[Mice](mice.md)", total("mice"), brandsOf("mice"), "Lights, battery"],
    [
      "[Headsets](headsets.md)",
      total("headsets"),
      brandsOf("headsets"),
      "Battery, some lights",
    ],
  ],
)}

## Good to know

- Only the models marked ✅ have been tried on real hardware. The rest are new.
- Lights are off by default: turn each kind on in the app under Lighting.
- Close the maker's own app (iCUE, Synapse, G HUB, SteelSeries GG, NGENUITY, Armoury Crate, MSI Center…). Two programs sending colors to one device fight each other, so Peripheral Hub pauses that brand's keyboards, mice and headsets while its app runs. Armoury Crate is the exception, because it runs all the time: just don't use its RGB page.
- Colors are only shown, not saved on the device. Its own lighting comes back when the app closes, or after replugging. [Some graphics cards](graphics-cards.md) are the exception.
- Not here? [Ask for it](https://github.com/Mohammad-Houry1/peripheral-hub/issues), or [add it yourself](../../HARDWARE.md#adding-a-device).
`;

mkdirSync(new URL("docs/supported/", root), { recursive: true });
for (const [name, text] of Object.entries(pages))
  writeFileSync(
    new URL(`docs/supported/${name}.md`, root),
    text.replace("\n", `\n\n${generated}\n`),
  );
