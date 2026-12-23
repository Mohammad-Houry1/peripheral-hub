# Supported motherboards

<!-- Made by tools/support-pages.mjs from support/. Change the lists there, not this page. -->

[← All supported hardware](README.md)

The app sets the board's own lights and whatever is plugged into its RGB headers. Pick your CPU socket:

| Socket | For | Gigabyte | MSI | ASUS and ASRock |
| --- | --- | --- | --- | --- |
| [AM5](#am5-amd-ryzen-7000-and-newer) | AMD Ryzen 7000 and newer | 135 | 55 | [Found by their chip](#asus-and-asrock) |
| [AM4](#am4-amd-ryzen-1000-to-5000) | AMD Ryzen 1000 to 5000 | 74 | 23 | [Found by their chip](#asus-and-asrock) |
| [LGA 1851](#lga-1851-intel-core-ultra-200) | Intel Core Ultra 200 | 65 | 6 | [Found by their chip](#asus-and-asrock) |
| [LGA 1700](#lga-1700-intel-core-12th-to-14th-gen) | Intel Core 12th to 14th gen | 190 | 31 | [Found by their chip](#asus-and-asrock) |
| [LGA 1200](#lga-1200-intel-core-10th-and-11th-gen) | Intel Core 10th and 11th gen | 62 | 23 | [Found by their chip](#asus-and-asrock) |
| [LGA 1151](#lga-1151-intel-core-6th-to-9th-gen) | Intel Core 6th to 9th gen | 11 | 5 | [Found by their chip](#asus-and-asrock) |
| [LGA 2066](#lga-2066) | Workstations | 4 | – | [Found by their chip](#asus-and-asrock) |
| [LGA 3647](#lga-3647) | Workstations | 1 | – | [Found by their chip](#asus-and-asrock) |
| [sTR5](#str5) | Workstations | 2 | – | [Found by their chip](#asus-and-asrock) |
| [sTRX4](#strx4) | Workstations | 4 | 2 | [Found by their chip](#asus-and-asrock) |
| [TR4](#tr4) | Workstations | – | 1 | [Found by their chip](#asus-and-asrock) |

## ASUS and ASRock

These boards tell the app which lights they have, so there is no list of models and new ones work too, on any socket:

- **ASUS:** Every ASUS board with a USB Aura lighting chip (most RGB boards since about 2019). Look for "Aura" on the board's page.
- **ASRock:** Every ASRock board with a USB Polychrome lighting chip (most RGB boards since about 2020). Look for "Polychrome" on the board's page.

None has been tested with this app yet. Boards whose lights hang on another bus (most from before 2019) aren't supported: reaching it needs a driver with full access to the PC.

## Gigabyte and MSI

These are listed one by one, because the chip doesn't say which light is which. ✅ means someone has tried it on the real thing. The others use commands known from public research on that exact model, but nobody has confirmed them with this app yet. If you have one, please [say how it went](https://github.com/Mohammad-Houry1/peripheral-hub/issues).

## AM5: AMD Ryzen 7000 and newer

### Gigabyte AM5

<details>
<summary>135 models</summary>

| Model | Lights you can set |
| --- | --- |
| A620I AX | Addressable header 1, RGB strip header |
| A620M C-Y1 | Addressable header, RGB strip header |
| A620M DS3H | Addressable header, RGB strip header |
| A620M GAMING X | Addressable header, RGB strip header |
| A620M GAMING X AX | Addressable header, RGB strip header |
| A620M H | Addressable header, RGB strip header |
| A620M S2H | Addressable header, RGB strip header |
| B650 AERO G | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B650 AORUS ELITE | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, Chipset, RGB strip header 2 |
| B650 AORUS ELITE AX | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, Chipset, RGB strip header 2 |
| B650 AORUS ELITE AX ICE | Addressable headers 1 and 3, Addressable header 2, Chipset, RGB strip header |
| B650 AORUS ELITE AX V2 | Addressable headers 1 and 3, Addressable header 2, Chipset, RGB strip header |
| B650 AORUS ELITE V2 | Addressable headers 1 and 3, Addressable header 2, Chipset, RGB strip header |
| B650 AORUS PRO AX | Addressable header 1, Addressable header 2, I/O cover (Top), RGB strip header 1, CPU cooler header, I/O cover (Bottom), RGB strip header 2 |
| B650 EAGLE | Addressable headers 1 and 3, Addressable header 2, RGB strip header |
| B650 EAGLE AX | Addressable headers 1 and 3, Addressable header 2, RGB strip header |
| B650 GAMING X | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B650 GAMING X AX | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B650 GAMING X AX V2 | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B650 UD AC-Y1 | Addressable header 3, RGB strip header |
| B650 UD AX-Y1 | Addressable header 3, RGB strip header |
| B650E AORUS ELITE X AX ICE | Addressable headers 1 and 3, Addressable header 2, Chipset, RGB strip header |
| B650E AORUS MASTER | Addressable header 1, Addressable header 2, I/O cover (Top), RGB strip header 1, CPU cooler header, I/O cover (Bottom), RGB strip header 2 |
| B650E AORUS PRO X USB4 | Addressable header 1, Addressable header 2, I/O cover (Top), Chipset, I/O cover (Bottom), RGB strip header |
| B650E AORUS STEALTH ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, I/O cover, Chipset |
| B650E AORUS TACHYON | Addressable header, CPU cooler header, RGB strip header |
| B650E EAGLE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B650E EAGLE WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B650EM C | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B650EM DS3H WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B650EM FORCE WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B650I AORUS ULTRA | Addressable header, RGB strip header |
| B650I AX | Addressable header, RGB strip header |
| B650M AORUS ELITE | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, Chipset, RGB strip header 2 |
| B650M AORUS ELITE AX | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, Chipset, RGB strip header 2 |
| B650M AORUS ELITE AX ICE | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, Chipset, RGB strip header 2 |
| B650M AORUS PRO AX | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, Chipset, RGB strip header 2 |
| B650M C V2-Y1 | Addressable header, RGB strip header |
| B650M C V3-Y1 | Addressable header, RGB strip header |
| B650M C-Y1 | Addressable header, RGB strip header |
| B650M D2H | Addressable header, RGB strip header |
| B650M D2HP | Addressable header, RGB strip header |
| B650M D3HP | Addressable header 1, Addressable header 2, RGB strip header |
| B650M D3HP AX | Addressable header 1, Addressable header 2, RGB strip header |
| B650M DS3H | Addressable header, RGB strip header |
| B650M GAMING PLUS WIFI | Addressable header 1, Addressable header 2, RGB strip header |
| B650M GAMING WIFI | Addressable header 1, Addressable header 2, RGB strip header |
| B650M GAMING WIFI6E | Addressable header 1, Addressable header 2, RGB strip header |
| B650M GAMING X AX | Addressable header, RGB strip header, Chipset |
| B650M H | Addressable header, RGB strip header |
| B650M K | Addressable header, RGB strip header |
| B650M S2H | Addressable header, RGB strip header |
| B840 EAGLE WIFI6E | Addressable header 1, Addressable header 2, RGB strip header |
| B840 GAMING X WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B840M AORUS ELITE WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| B840M D2H | Addressable header 1, Addressable header 2, RGB strip header |
| B840M D3HP | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B840M D3HP WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B840M DS3H | Addressable header 1, Addressable header 2, RGB strip header |
| B840M DS3H WIFI6 | Addressable header 1, Addressable header 2, RGB strip header |
| B840M EAGLE WIFI6 | Addressable header 1, Addressable header 2, RGB strip header |
| B840M FORCE WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B840M GAMING PLUS WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B840M GAMING X WIFI6E | Addressable header 1, Addressable header 2, RGB strip header |
| B840M H | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850 AI TOP | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850 AORUS ELITE WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| B850 AORUS ELITE WIFI7 ICE | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| B850 AORUS ELITE X3D | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, I/O cover, Chipset |
| B850 AORUS ELITE-P ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, I/O cover, Chipset |
| B850 AORUS STEALTH | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850 AORUS STEALTH ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850 EAGLE ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850 EAGLE WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850 EAGLE WIFI7 ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850 GAMING WIFI6 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850 GAMING X WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| B850I AORUS PRO | Addressable header 1, Addressable header 2, RGB strip header |
| B850M AORUS ELITE | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| B850M AORUS ELITE WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| B850M AORUS ELITE WIFI6E ICE | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| B850M AORUS ELITE WIFI7 ICE-P | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| B850M AORUS PRO WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| B850M AORUS STEALTH | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, RAM light |
| B850M AORUS STEALTH ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, RAM light |
| B850M C | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850M D3HP | Addressable header 1, Addressable header 2, RGB strip header |
| B850M DS3H | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850M DS3H ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850M EAGLE WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850M EAGLE WIFI6E ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850M EAGLE WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850M FORCE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850M FORCE V2 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850M FORCE WF6E V2 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850M FORCE WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B850M GAMING X WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| X670 AORUS ELITE AX | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| X670 GAMING X AX | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| X670 GAMING X AX V2 | Addressable headers 1 and 3, Addressable header 2, RGB strip header |
| X670E AORUS MASTER | Addressable header 1, Addressable header 2, I/O cover (Top), RGB strip header 1, CPU cooler header, I/O cover (Bottom), RGB strip header 2 |
| X670E AORUS PRO X | Addressable headers 1 and 3, Addressable header 2, I/O cover (Top), I/O cover (Bottom), RGB strip header |
| X670E AORUS XTREME | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| X870 AORUS ELITE WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| X870 AORUS ELITE WIFI7 ICE | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| X870 AORUS ELITE X3D | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, Chipset |
| X870 AORUS ELITE X3D ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, Chipset |
| X870 AORUS INFINITY | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, I/O cover, Chipset |
| X870 AORUS STEALTH | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, Slogan |
| X870 AORUS STEALTH ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, Slogan |
| X870 AORUS TACHYON ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| X870 EAGLE WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| X870 GAMING WIFI6 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| X870 GAMING WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| X870 GAMING X WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| X870E AERO X3D DARK WOOD | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, I/O cover, Chipset |
| X870E AERO X3D WOOD | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, I/O cover, Chipset |
| X870E AORUS ELITE WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, Chipset |
| X870E AORUS ELITE WIFI7 ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, Chipset |
| X870E AORUS ELITE X3D | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, I/O cover, Chipset |
| X870E AORUS ELITE X3D ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, I/O cover, Chipset |
| X870E AORUS MASTER | Addressable header 1, Addressable header 2, Addressable header 3, Addressable header 4, RGB strip header, I/O cover, Chipset |
| X870E AORUS MASTER X3D | Addressable header 1, Addressable header 2, Addressable header 3, Addressable header 4, RGB strip header, I/O cover, Chipset |
| X870E AORUS MASTER X3D ICE | Addressable header 1, Addressable header 2, Addressable header 3, Addressable header 4, RGB strip header, I/O cover, Chipset |
| X870E AORUS PRO | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, I/O cover, Chipset |
| X870E AORUS PRO ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, I/O cover, Chipset |
| X870E AORUS PRO X3D | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, I/O cover, Chipset |
| X870E AORUS PRO X3D ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, I/O cover, Chipset |
| X870E AORUS XTREME AI TOP | Addressable header 1, Addressable header 2, Addressable header 3, Wi-Fi antenna, RGB strip header, I/O cover, Chipset |
| X870E AORUS XTREME X3D AI TOP | Addressable header 1, Addressable header 2, Addressable header 3, Addressable header 4, Wi-Fi antenna, RGB strip header |
| X870E EAGLE WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, Chipset |
| X870E EAGLE X3D WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, Chipset |
| X870I AORUS PRO ICE | Addressable header 1, Addressable header 2, RGB strip header |
| X870M AORUS ELITE WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| X870M AORUS ELITE WIFI7 ICE | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |

</details>

### MSI AM5

<details>
<summary>55 models</summary>

| Model | Lights you can set |
| --- | --- |
| B650 GAMING PLUS WIFI (MS-7E26) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2 |
| B650M GAMING PLUS WIFI (MS-7E24) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2 |
| B650M GAMING WIFI (MS-7E30) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2 |
| B650M PROJECT ZERO (MS-7E09) | Addressable header 1, Addressable header 2, Addressable header 3 |
| B840M GAMING WIFI6E (MS-7E76) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| B850 GAMING PLUS WIFI (MS-7E56) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| B850 GAMING PLUS WIFI PZ (MS-7E75) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| B850 GAMING PLUS WIFI6E (MS-7E80) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| B850 GAMING PRO WIFI6E (MS-7E89) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| B850M GAMING PLUS WIFI (MS-7E66) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| B850M GAMING PLUS WIFI6E (MS-7E81) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| B850M GAMING WIFI (MS-7E82) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| B850M GAMING WIFI6E (MS-7E87) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| B850MPOWER (MS-7E83) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| MAG B650 TOMAHAWK WIFI (MS-7D75) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2 |
| MAG B650M MORTAR WIFI (MS-7D76) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2 |
| MAG B850 TOMAHAWK MAX WIFI (MS-7E62) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| MAG B850 TOMAHAWK WIFI (MS-7E53) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| MAG B850M MORTAR WIFI (MS-7E61) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| MAG X670E TOMAHAWK WIFI (MS-7E12) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2 |
| MAG X870 TOMAHAWK WIFI (MS-7E51) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| MAG X870E GAMING MAX WIFI (MS-7E86) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| MAG X870E TOMAHAWK MAX WIFI (MS-7E59) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| MAG X870E TOMAHAWK MAX WIFI PZ (MS-7E84) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| MAG X870E TOMAHAWK WIFI (MS-7E59) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| MEG X670E ACE (MS-7D69) | RGB strip header 1, Addressable header 1, Addressable header 2, Addressable header 3, Board light 1, Board light 2, Board lights |
| MEG X870E ACE MAX (MS-7E85) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3, Board light 1, Board light 2 |
| MPG B650 CARBON WIFI (MS-7D74) | RGB strip header 1, Addressable header 1, Addressable header 2, Addressable header 3, Board light 1 |
| MPG B650 EDGE WIFI (MS-7E10) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2, Board light 1 |
| MPG B650I EDGE WIFI (MS-7D73) | Addressable header 1 |
| MPG B850 EDGE TI WIFI (MS-7E62) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3, Board light 1 |
| MPG B850I EDGE TI WIFI (MS-7E79) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| MPG X670E Carbon WIFI (MS-7D70) | RGB strip header 1, Addressable header 1, Addressable header 2, Board light 1 |
| MPG X870E CARBON WIFI (MS-7E49) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| MPG X870E EDGE TI WIFI (MS-7E59) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3, Board light 1 |
| MPG X870I EDGE TI EVO WIFI (MS-7E50) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| PRO A620M-B (MS-7E28) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2, Board light 1, Board light 2, Board lights |
| PRO B650-P WIFI (MS-7D78) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2 |
| PRO B650M-A WIFI (MS-7D77) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2 |
| PRO B650M-P (MS-7E27) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2 |
| PRO B840-P WIFI (MS-7E57) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| PRO B850-P WIFI (MS-7E56) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| PRO B850-S EVO WIFI (MS-7E97) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| PRO B850-S WIFI6E (MS-7E80) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| PRO B850M-A WIFI (MS-7E66) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| PRO B850M-A WIFI PZ (MS-7E78) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| PRO B850M-P WIFI (MS-7E71) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| PRO B850M-VC WIFI6E (MS-7E71) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| PRO X670-P WIFI (MS-7D67) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| PRO X870-P WIFI (MS-7E47) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| PRO X870E-P WIFI (MS-7E70) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| PRO X870E-S EVO WIFI (MS-7E86) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| X670E GAMING PLUS WIFI (MS-7E16) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2 |
| X870 GAMING PLUS WIFI (MS-7E47) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| X870E GAMING PLUS WIFI (MS-7E70) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |

</details>

## AM4: AMD Ryzen 1000 to 5000

### Gigabyte AM4

<details>
<summary>74 models</summary>

| Model | Lights you can set |
| --- | --- |
| A520 AORUS ELITE | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| A520I AC | Addressable header, RGB strip header |
| A520M AORUS ELITE | Addressable header 1, Addressable header 2, RGB strip header 1, Aorus logo, RGB strip header 2 |
| A520M DS3H | Addressable header, RGB strip header |
| A520M DS3H AC | Addressable header, RGB strip header |
| A520M H | Addressable header, RGB strip header |
| A520M H ARGB | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| A520M S2H | Addressable header, RGB strip header |
| B450 GAMING X | Addressable headers, CPU cooler header, RGB strip header |
| B450M D3HP | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B450M D3HP WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B450M DS3H V3-CF | Addressable header 1, Addressable header 2, CPU cooler header, RGB strip header |
| B450M DS3H WIFI-CF | Addressable header 1, Addressable header 2, CPU cooler header, RGB strip header |
| B450M H ARGB | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B550 AORUS ELITE | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, CPU cooler header, PCI-E light, RGB strip header 2 |
| B550 AORUS ELITE AX | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, CPU cooler header, PCI-E light, RGB strip header 2 |
| B550 AORUS ELITE AX V2 | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, CPU cooler header, PCI-E light, RGB strip header 2 |
| B550 AORUS ELITE AX V3 | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, CPU cooler header, PCI-E light, RGB strip header 2 |
| B550 AORUS ELITE V2 | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, CPU cooler header, PCI-E light, RGB strip header 2 |
| B550 AORUS MASTER | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550 AORUS PRO | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, CPU cooler header, PCI-E light, RGB strip header 2 |
| B550 AORUS PRO AC | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, CPU cooler header, PCI-E light, RGB strip header 2 |
| B550 AORUS PRO AX | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, CPU cooler header, PCI-E light, RGB strip header 2 |
| B550 AORUS PRO V2 | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, CPU cooler header, PCI-E light, RGB strip header 2 |
| B550 EAGLE | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550 EAGLE WIFI6 | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550 GAMING X | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550 GAMING X V2 | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550 UD AC | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550 UD AC-Y1 | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550 UD WIFI6E | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550 VISION D | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550 VISION D-P | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550 X EAGLE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B550 X EAGLE WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B550 X GAMING | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B550 X GAMING WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B550I AORUS PRO AX | Addressable header, Board edge (Top), Board edge (Top Middle), Board edge (Bottom Middle), Board edge (Bottom), RGB strip header |
| B550M AORUS ELITE | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550M AORUS ELITE AX | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550M AORUS PRO | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, PCI-E light, RGB strip header 2 |
| B550M AORUS PRO AX | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, PCI-E light, RGB strip header 2 |
| B550M AORUS PRO-P | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, PCI-E light, RGB strip header 2 |
| B550M C | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B550M DS3H | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550M DS3H AC | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550M DS3H AC R2 | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550M DS3H R2 | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550M GAMING | Addressable header, RGB strip header |
| B550M GAMING X | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B550M GAMING X WIFI6 | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| B550M GAMING X WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B550M H | Addressable header, RGB strip header |
| B550M H ARGB | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B550M S2H | Addressable header, RGB strip header |
| B550M X AORUS ELITE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B550M X AORUS ELITE WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| X570 AORUS ELITE | Addressable header 1, Addressable header 2, I/O cover, CPU cooler header, PCI-E light, RGB strip headers |
| X570 AORUS ELITE WIFI | Addressable header 1, Addressable header 2, I/O cover, CPU cooler header, PCI-E light, RGB strip headers |
| X570 AORUS MASTER | Addressable headers, I/O cover, PCI-E light, RGB strip headers |
| X570 AORUS PRO | Addressable header 1, Addressable header 2, I/O cover, CPU cooler header, PCI-E light, RGB strip headers |
| X570 AORUS PRO WIFI | Addressable header 1, Addressable header 2, I/O cover, CPU cooler header, PCI-E light, RGB strip headers |
| X570 AORUS ULTRA | Addressable header 1, Addressable header 2, I/O cover, CPU cooler header, PCI-E light, RGB strip headers |
| X570 AORUS XTREME | Addressable headers, I/O cover, PCI-E light, Chipset, RGB strip headers |
| X570 GAMING X | Addressable header 1, Addressable header 2, CPU cooler header, RGB strip headers |
| X570 I AORUS PRO WIFI | Addressable header, Board edge (Top), Board edge (Top Middle), Board edge (Bottom Middle), Board edge (Bottom), RGB strip header |
| X570S AERO G | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| X570S AORUS ELITE | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, Board edge, RGB strip header 2 |
| X570S AORUS ELITE AX | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, Board edge, RGB strip header 2 |
| X570S AORUS MASTER | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, CPU cooler header, RGB strip header 2 |
| X570S AORUS PRO AX | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, CPU cooler header, PCI-E light, RGB strip header 2 |
| X570S GAMING X | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, Board edge, RGB strip header 2 |
| X570S I AORUS PRO AX | Addressable header, Board edge (Top), Board edge (Top Middle), Board edge (Bottom Middle), Board edge (Bottom), RGB strip header |
| X570S UD | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, RGB strip header 2 |

</details>

### MSI AM4

<details>
<summary>23 models</summary>

| Model | Lights you can set |
| --- | --- |
| A520M PRO (MS-7D14) | RGB strip header 1, Addressable header 1 |
| B450 GAMING PRO CARBON (MS-7B85) | RGB strip header 1, RGB strip header 2, Addressable header 1, Board lights |
| B450M BAZOOKA MAX WIFI (MS-7C87) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2 |
| B550M PRO-VDH WIFI (MS-7C95) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2, Board lights |
| MAG B450 TOMAHAWK MAX (MS-7C02) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2, Board lights |
| MAG B550 TOMAHAWK (MS-7C91) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2, Board lights |
| MAG B550 TOMAHAWK WIFI (MS-7C91) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| MAG B550M MORTAR (MS-7C94) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| MAG X570 TOMAHAWK WIFI (MS-7C84) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2, Board lights |
| MAG X570S TOMAHAWK MAX WIFI (MS-7D54) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2, Board lights |
| MEG B550 UNIFY (MS-7D13) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| MEG X570 ACE (MS-7C35) | RGB strip header 1, Addressable header 1, Addressable header 2, Board light 1 |
| MEG X570 GODLIKE (MS-7C34) | RGB strip header 1, Addressable header 1, Addressable header 2, Board light 1, Board light 2 |
| MEG X570S ACE MAX (MS-7D50) | RGB strip header 1, Addressable header 1, Addressable header 2, Board light 1, Board lights |
| MEG X570S UNIFY-X MAX (MS-7D51) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| MPG B550 GAMING CARBON WIFI (MS-7C90) | RGB strip header 1, Addressable header 1, Addressable header 2, Board light 1, Board lights |
| MPG B550 GAMING PLUS (MS-7C56) | RGB strip header 1, Addressable header 1, Addressable header 2, Board lights |
| MPG B550I GAMING EDGE WIFI (MS-7C92) | Addressable header 1 |
| MPG X570 GAMING PLUS (MS-7C37) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2, Board lights |
| MPG X570 GAMING PRO CARBON WIFI (MS-7B93) | RGB strip header 1, Addressable header 1, Addressable header 2, Board light 1, Board lights |
| MPG X570S CARBON EK X (MS-7D52) | RGB strip header 1, Addressable header 1, Addressable header 2, Board light 1, Board lights |
| MPG X570S EDGE MAX WIFI (MS-7D53) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2, Board lights |
| PRESTIGE X570 CREATION (MS-7C36) | RGB strip header 1, Addressable header 1, Addressable header 2, Board light 1, Board lights |

</details>

## LGA 1851: Intel Core Ultra 200

### Gigabyte LGA 1851

<details>
<summary>65 models</summary>

| Model | Lights you can set |
| --- | --- |
| B860 AORUS ELITE WIFI7 ICE | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| B860 DS3H | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B860 DS3H WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B860 EAGLE WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| B860 GAMING X WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| B860I AORUS PRO ICE | Addressable header 1, Addressable header 2 |
| B860M AORUS ELITE | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| B860M AORUS ELITE WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| B860M AORUS ELITE WIFI6E ICE | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| B860M AORUS PRO WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| B860M C | Addressable header 1, Addressable header 2, Addressable header 3, PCI-E light, RGB strip header |
| B860M D | Addressable header 1, Addressable header 2 |
| B860M D2H | Addressable header 1, Addressable header 2, Addressable header 3, PCI-E light |
| B860M D3HP | Addressable header 1, Addressable header 2 |
| B860M DS3H | Addressable header 1, Addressable header 2, Addressable header 3, PCI-E light, RGB strip header |
| B860M DS3H WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, PCI-E light, RGB strip header |
| B860M E | Addressable header 1, Addressable header 2 |
| B860M E GEN5 | Addressable header 1, Addressable header 2 |
| B860M EAGLE | Addressable header 1, Addressable header 2, Addressable header 3, PCI-E light |
| B860M EAGLE PLUS WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, PCI-E light, RGB strip header |
| B860M EAGLE V2 | Addressable header 1, Addressable header 2, Addressable header 3, PCI-E light |
| B860M EAGLE WIFI6 | Addressable header 1, Addressable header 2, Addressable header 3, PCI-E light |
| B860M EAGLE WIFI6 V2 | Addressable header 1, Addressable header 2, Addressable header 3, PCI-E light |
| B860M GAMING WIFI6 | Addressable header 1, Addressable header 2, Addressable header 3, PCI-E light |
| B860M GAMING X | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B860M GAMING X WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B860M H | Addressable header 1, Addressable header 2 |
| B860M K | Addressable header 1, Addressable header 2 |
| B860M K GEN5 | Addressable header 1, Addressable header 2 |
| B860M POWER | Addressable header 1, Addressable header 2, Addressable header 3, PCI-E light |
| H810M D2HX SI GEN5 | Addressable header 1 |
| H810M GAMING WIFI6 | Addressable header 1, Addressable header 2 |
| H810M GAMING WIFI6 GEN5 | Addressable header 1, Addressable header 2 |
| H810M H | Addressable header 1, Addressable header 2 |
| H810M H GEN5 | Addressable header 1, Addressable header 2 |
| H810M S2H | Addressable header 1, Addressable header 2 |
| H810M S2H GEN5 | Addressable header 1, Addressable header 2 |
| W880 AI TOP | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| Z890 AERO D | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| Z890 AERO G | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| Z890 AI TOP | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| Z890 AORUS ELITE DUO X | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| Z890 AORUS ELITE WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| Z890 AORUS ELITE WIFI7 ICE | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| Z890 AORUS ELITE WIFI7 PLUS | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| Z890 AORUS ELITE X ICE | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| Z890 AORUS MASTER | Addressable header 1, Addressable header 2, Addressable header 3, Addressable header 4, Chipset, RGB strip header, I/O cover |
| Z890 AORUS MASTER AI TOP | Addressable header 1, Addressable header 2, Addressable header 3, Addressable header 4, RGB strip header, I/O cover, Chipset |
| Z890 AORUS PRO ICE | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| Z890 AORUS TACHYON DUO X ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| Z890 AORUS TACHYON ICE | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| Z890 AORUS XTREME AI TOP | Addressable header 1, Addressable header 2, Addressable header 3, Addressable header 4, Wi-Fi antenna, RGB strip header, I/O cover |
| Z890 D PLUS | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| Z890 EAGLE | Addressable header 1, Addressable header 2, Addressable header 3, Game On LED, Chipset, RGB strip header, I/O cover |
| Z890 EAGLE PLUS | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| Z890 EAGLE WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, Game On LED, Chipset, RGB strip header, I/O cover |
| Z890 EAGLE WIFI7 PLUS ✅ | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header, Chipset, I/O cover |
| Z890 GAMING X WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, Game On LED, Chipset, RGB strip header, I/O cover |
| Z890 UD | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| Z890 UD WIFI6E | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| Z890I AORUS ULTRA | Addressable header 1, Addressable header 2, I/O cover |
| Z890M AORUS ELITE WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| Z890M AORUS ELITE WIFI7 ICE | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header, I/O cover |
| Z890M FORCE DUO X WIFI7 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| Z890M GAMING X | Addressable header 1, Addressable header 2 |

</details>

### MSI LGA 1851

<details>
<summary>6 models</summary>

| Model | Lights you can set |
| --- | --- |
| MAG Z890 TOMAHAWK WIFI (MS-7E32) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| MEG Z890 UNIFY-X (MS-7E20) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| PRO B860-P WIFI (MS-7E41) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| PRO Z890-P WIFI (MS-7E34) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| Z890 GAMING PLUS WIFI (MS-7E34) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |
| Z890 GAMING PLUS WIFI6E (MS-7E34) | Fan header, Addressable header 1, Addressable header 2, Addressable header 3 |

</details>

## LGA 1700: Intel Core 12th to 14th gen

### Gigabyte LGA 1700

<details>
<summary>190 models</summary>

| Model | Lights you can set |
| --- | --- |
| B660 AORUS ELITE AX DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, Board edge (Top), Board edge (Top Middle), RGB strip header 2 |
| B660 AORUS ELITE DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, Board edge (Top), Board edge (Top Middle), RGB strip header 2 |
| B660 AORUS MASTER | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Board edge (Top), Board edge (Top Middle), RGB strip header 2 |
| B660 AORUS MASTER DDR4 | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Board edge (Top), Board edge (Top Middle), RGB strip header 2 |
| B660 DS3H AC DDR4-Y1 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B660 DS3H AC-Y1 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B660 DS3H AX DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B660 DS3H DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B660 GAMING X | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B660 GAMING X AX DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B660 GAMING X DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B660I AORUS PRO DDR4 | Addressable header, Board edge (Top), Board edge (Top Middle), Board edge (Bottom Middle), Board edge (Bottom), RGB strip header |
| B660M AORUS ELITE AX DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B660M AORUS ELITE DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B660M AORUS PRO | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| B660M AORUS PRO AX | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| B660M AORUS PRO AX DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| B660M AORUS PRO DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| B660M D2H DDR4 | Addressable header, RGB strip header, PCI-E light |
| B660M D3H DDR4 | Addressable header, RGB strip header, PCI-E light |
| B660M DS3H AX DDR4 | Addressable header, RGB strip header, PCI-E light |
| B660M DS3H DDR4 | Addressable header, RGB strip header, PCI-E light |
| B660M GAMING AC | Addressable header, RGB strip header, PCI-E light |
| B660M GAMING AC DDR4 | Addressable header, RGB strip header, PCI-E light |
| B660M GAMING DDR4 | Addressable header, RGB strip header, PCI-E light |
| B660M GAMING X | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B660M GAMING X AX | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B660M GAMING X AX DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B660M GAMING X DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B660M POWER DDR4 | Addressable header, RGB strip header, PCI-E light |
| B760 AORUS ELITE | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760 AORUS ELITE AX | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760 AORUS ELITE AX DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760 AORUS ELITE DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760 AORUS MASTER DDR4 | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Board edge (Top), Board edge (Top Middle), RGB strip header 2 |
| B760 DS3H | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760 DS3H AC | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760 DS3H AC DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760 DS3H AX | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760 DS3H AX DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760 DS3H AX V2 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760 DS3H DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760 DS3H GEN5 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B760 DS3H WIFI6E GEN5 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B760 GAMING X | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760 GAMING X AX | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760 GAMING X AX DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760 GAMING X DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760 GAMING X DDR4 GEN5 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B760 GAMING X GEN5 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B760 GAMING X WIFI6E GEN5 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B760I AORUS PRO | Addressable header, Board edge (Top), Board edge (Top Middle), Board edge (Bottom Middle), Board edge (Bottom), RGB strip header |
| B760I AORUS PRO DDR4 | Addressable header, Board edge (Top), Board edge (Top Middle), Board edge (Bottom Middle), Board edge (Bottom), RGB strip header |
| B760M AORUS ARI WIFI6E DDR4 | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| B760M AORUS ELITE | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| B760M AORUS ELITE AX | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| B760M AORUS ELITE AX DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| B760M AORUS ELITE DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| B760M AORUS ELITE DDR4 GEN5 | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| B760M AORUS ELITE GEN5 | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| B760M AORUS ELITE WIFI6E D4 GEN5 | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| B760M AORUS ELITE WIFI6E GEN5 | Addressable header 1, Addressable header 2, Addressable header 3, Chipset, RGB strip header |
| B760M AORUS ELITE X AX | Addressable headers 1 and 3, Addressable header 2, I/O cover (Bottom), I/O cover (Bottom Middle), I/O cover (Top Middle), I/O cover (Top), RGB strip header 2 |
| B760M AORUS PRO | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Chipset, RGB strip header 2 |
| B760M AORUS PRO AX | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Chipset, RGB strip header 2 |
| B760M AORUS PRO AX DDR4 | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Chipset, RGB strip header 2 |
| B760M AORUS PRO DDR4 | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Chipset, RGB strip header 2 |
| B760M C | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760M C V2 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760M C V3 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B760M D2H | Addressable header, RGB strip header 1, PCI-E light |
| B760M D2H DDR4 | Addressable header, RGB strip header 1, PCI-E light |
| B760M D3H | Addressable header, RGB strip header 1, PCI-E light |
| B760M D3H DDR4 | Addressable header, RGB strip header 1, PCI-E light |
| B760M D3HP | Addressable header, RGB strip header 1, PCI-E light |
| B760M D3HP DDR4 | Addressable header, RGB strip header 1, PCI-E light |
| B760M D3HP WIFI6 | Addressable header, RGB strip header 1, PCI-E light |
| B760M DS3H | Addressable header, RGB strip header 1, PCI-E light |
| B760M DS3H AX | Addressable header, RGB strip header 1, PCI-E light |
| B760M DS3H AX DDR4 | Addressable header, RGB strip header 1, PCI-E light |
| B760M DS3H DDR4 | Addressable header, RGB strip header 1, PCI-E light |
| B760M DS3H DDR4 GEN5 | Addressable header 1, Addressable header 2, PCI-E light, RGB strip header |
| B760M DS3H GEN5 | Addressable header 1, Addressable header 2, PCI-E light, RGB strip header |
| B760M DS3H WIFI6E DDR4 GEN5 | Addressable header 1, Addressable header 2, PCI-E light, RGB strip header |
| B760M DS3H WIFI6E GEN5 | Addressable header 1, Addressable header 2, PCI-E light, RGB strip header |
| B760M G AX | Addressable header 1, Addressable header 2, RGB strip header, PCI-E light |
| B760M GAMING | Addressable header, RGB strip header 1, PCI-E light |
| B760M GAMING AC | Addressable header, RGB strip header 1, PCI-E light |
| B760M GAMING AC DDR4 | Addressable header, RGB strip header 1, PCI-E light |
| B760M GAMING AC DDR4 GEN5 | Addressable header 1, Addressable header 2, PCI-E light, RGB strip header |
| B760M GAMING DDR4 | Addressable header, RGB strip header 1, PCI-E light |
| B760M GAMING PLUS WIFI DDR4 | Addressable header, RGB strip header 1, PCI-E light |
| B760M GAMING WIFI | Addressable header 1, Addressable header 2, RGB strip header, PCI-E light |
| B760M GAMING WIFI PLUS | Addressable header 1, Addressable header 2, RGB strip header, PCI-E light |
| B760M GAMING WIFI6 PLUS GEN5 | Addressable header 1, Addressable header 2, PCI-E light, RGB strip header |
| B760M GAMING WIFI6E DDR4 GEN5 | Addressable header 1, Addressable header 2, PCI-E light, RGB strip header |
| B760M GAMING WIFI6E GEN5 | Addressable header 1, Addressable header 2, PCI-E light, RGB strip header |
| B760M GAMING X | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760M GAMING X AX | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760M GAMING X AX DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760M GAMING X DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B760M GAMING X DDR4 GEN5 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B760M GAMING X GEN5 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B760M GAMING X WIFI6E DDR4 GEN5 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B760M GAMING X WIFI6E GEN5 | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| B760M H V2 | Addressable header 1, Addressable header 2 |
| B760M POWER | Addressable header, RGB strip header |
| B760M POWER DDR4 | Addressable header, RGB strip header |
| H610M D3H DDR4 | Addressable header 1, Addressable header 2 |
| H610M D3H WIFI DDR4 | Addressable header 1, Addressable header 2 |
| H610M D3W | Addressable header 1, Addressable header 2 |
| H610M D3W WIFI6 | Addressable header 1, Addressable header 2 |
| H610M GAMING WIFI DDR4 | Addressable header 1, Addressable header 2 |
| W790 AI TOP | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |
| Z690 AERO D | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z690 AERO G | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z690 AERO G DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z690 AORUS ELITE | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Board edge (Top), Board edge (Top Middle), RGB strip header 2 |
| Z690 AORUS ELITE AX | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z690 AORUS ELITE AX DDR4 | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Board edge (Top), Board edge (Top Middle), RGB strip header 2 |
| Z690 AORUS ELITE AX DDR4 V2 | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Board edge (Top), Board edge (Top Middle), RGB strip header 2 |
| Z690 AORUS ELITE DDR4 | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Board edge (Top), Board edge (Top Middle), RGB strip header 2 |
| Z690 AORUS ELITE DDR4 V2 | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Board edge (Top), Board edge (Top Middle), RGB strip header 2 |
| Z690 AORUS ELITE STEALTH | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, RGB strip header 2 |
| Z690 AORUS MASTER | Addressable header 1, Addressable header 2, I/O cover (Top), RGB strip header 1, Chipset, I/O cover (Bottom), RGB strip header 2 |
| Z690 AORUS PRO | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, RGB strip header 2 |
| Z690 AORUS PRO DDR4 | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, RGB strip header 2 |
| Z690 AORUS TACHYON | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| Z690 AORUS ULTRA | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, RGB strip header 2 |
| Z690 AORUS XTREME | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z690 AORUS XTREME WB | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z690 GAMING X | Addressable header 1, Addressable header 2, RGB strip header 1, Board edge (Top), Board edge (Top Middle), RGB strip header 2 |
| Z690 GAMING X DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, Board edge (Top), Board edge (Top Middle), RGB strip header 2 |
| Z690 GAMING X DDR4 V2 | Addressable header 1, Addressable header 2, RGB strip header 1, Board edge (Top), Board edge (Top Middle), RGB strip header 2 |
| Z690 UD | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z690 UD AC-Y1 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z690 UD AX | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z690 UD AX DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z690 UD AX DDR4 V2 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z690 UD AX V2 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z690 UD DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z690 UD DDR4 V2 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z690I A ULTRA LITE | Addressable header, Board edge (Top), Board edge (Top Middle), Board edge (Bottom Middle), Board edge (Bottom), RGB strip header |
| Z690I A ULTRA LITE D4 | Addressable header, Board edge (Top), Board edge (Top Middle), Board edge (Bottom Middle), Board edge (Bottom), RGB strip header |
| Z690I A ULTRA PLUS | Addressable header, Board edge (Top), Board edge (Top Middle), Board edge (Bottom Middle), Board edge (Bottom), RGB strip header |
| Z690I A ULTRA PLUS D4 | Addressable header, Board edge (Top), Board edge (Top Middle), Board edge (Bottom Middle), Board edge (Bottom), RGB strip header |
| Z690I AORUS ULTRA | Addressable header, Board edge (Top), Board edge (Top Middle), Board edge (Bottom Middle), Board edge (Bottom), RGB strip header |
| Z690I AORUS ULTRA DDR4 | Addressable header, Board edge (Top), Board edge (Top Middle), Board edge (Bottom Middle), Board edge (Bottom), RGB strip header |
| Z690M AORUS ELITE AX DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z690M AORUS ELITE DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z690M DS3H DDR4 | Addressable header, RGB strip header, PCI-E light |
| Z790 A PRO X WIFI7 | Addressable headers 1 and 3, Addressable header 2, I/O cover (Top), I/O cover (Bottom), RGB strip header |
| Z790 AERO G | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z790 AORUS ELITE | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| Z790 AORUS ELITE AX | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| Z790 AORUS ELITE AX DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| Z790 AORUS ELITE AX ICE | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| Z790 AORUS ELITE AX-W | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| Z790 AORUS ELITE DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| Z790 AORUS ELITE X AX | Addressable headers 1 and 3, Addressable header 2, Chipset, RGB strip header |
| Z790 AORUS ELITE X WIFI7 | Addressable headers 1 and 3, Addressable header 2, Chipset, RGB strip header |
| Z790 AORUS ELITE X-YM | Addressable headers 1 and 3, Addressable header 2, Chipset, RGB strip header |
| Z790 AORUS MASTER | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z790 AORUS MASTER X | Addressable headers 1 and 3, Addressable header 2, RGB strip header |
| Z790 AORUS PRO X | Addressable headers 1 and 3, Addressable header 2, I/O cover (Top), I/O cover (Bottom), RGB strip header |
| Z790 AORUS TACHYON | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| Z790 AORUS TACHYON X | Addressable headers 1 and 3, Addressable header 2, Chipset, RGB strip header |
| Z790 AORUS XTREME | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z790 AORUS XTREME X | Addressable headers 1 and 3, Addressable header 2, RGB strip header 1, RGB strip header 3, RGB strip header 2 |
| Z790 AORUS XTREME X ICE | Addressable headers 1 and 3, Addressable header 2, RGB strip header 1, RGB strip header 3, RGB strip header 2 |
| Z790 D | Addressable header 1, Addressable header 2 |
| Z790 D AC | Addressable header 1, Addressable header 2 |
| Z790 D AX | Addressable header 1, Addressable header 2 |
| Z790 D DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z790 D WIFI | Addressable header 1, Addressable header 2 |
| Z790 EAGLE | Addressable header 1, Addressable header 2 |
| Z790 EAGLE AX | Addressable header 1, Addressable header 2 |
| Z790 GAMING PLUS AX | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z790 GAMING X | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z790 GAMING X AX | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z790 S DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z790 S WIFI DDR4 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z790 UD | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z790 UD AC | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z790 UD AX | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z790 UD WIFI7 | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z790I AORUS ULTRA | Addressable header, Board edge (Top), Board edge (Top Middle), Board edge (Bottom Middle), Board edge (Bottom), RGB strip header |
| Z790M AORUS ELITE | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| Z790M AORUS ELITE AX | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| Z790M AORUS ELITE AX ICE | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |

</details>

### MSI LGA 1700

<details>
<summary>31 models</summary>

| Model | Lights you can set |
| --- | --- |
| B760M BOMBER DDR4 (MS-7D90) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| MAG B660 MORTAR MAX WIFI DDR4 (MS-7D97) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| MAG B660 MORTAR WIFI DDR4 (MS-7D42) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| MAG B660M TOMAHAWK WIFI DDR4 (MS-7D41) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2 |
| MAG B760 TOMAHAWK WIFI DDR5 (MS-7D96) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2 |
| MAG B760M MORTAR MAX (MS-7E01) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| MAG Z690 TOMAHAWK WIFI DDR4 (MS-7D32) | RGB strip header 1, Addressable header 1, Addressable header 2, Addressable header 3 |
| MAG Z790 TOMAHAWK MAX WIFI (MS-7E25) | RGB strip header 1, Addressable header 1, Addressable header 2, Addressable header 3 |
| MAG Z790 TOMAHAWK WIFI (MS-7D91) | RGB strip header 1, Addressable header 1, Addressable header 2, Addressable header 3 |
| MEG Z690 ACE (MS-7D27) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| MEG Z690 UNIFY-X (MS-7D28) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| MEG Z690I UNIFY (MS-7D29) | Addressable header 1 |
| MEG Z790 ACE (MS-7D86) | RGB strip header 1, Addressable header 1, Addressable header 2, Addressable header 3, Board light 1, Board light 2 |
| MPG B760i EDGE WIFI DDR4 (MS-7D40) | RGB strip header 1, Addressable header 1 |
| MPG Z690 CARBON WIFI (MS-7D30) | RGB strip header 1, Addressable header 1, Addressable header 2, Board light 1, Board lights |
| MPG Z690 EDGE WIFI DDR4 (MS-7D31) | RGB strip header 1, Addressable header 1, Addressable header 2, Addressable header 3, Board light 1, Board lights |
| MPG Z790 CARBON WIFI (MS-7D89) | RGB strip header 1, Addressable header 1, Addressable header 2, Addressable header 3, Board light 1 |
| MPG Z790-S WIFI (MS-7D88) | RGB strip header 1 |
| MPG Z790I EDGE WIFI (MS-7E03) | Addressable header 1 |
| PRO B660-A DDR4 (MS-7D59) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| PRO B660M-A WIFI DDR4 (MS-7D43) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| PRO B760-P WIFI DDR4 (MS-7D98) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| PRO B760M-A WIFI DDR4 (MS-7D99) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| PRO B760M-VC WIFI (MS-7D37) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| PRO H610M-G DDR4 (MS-7D46) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| PRO Z690-A WIFI DDR4 (MS-7D25) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| PRO Z690-P DDR4 (MS-7D36) | RGB strip header 1, Addressable header 1 |
| PRO Z790-A WIFI DDR4 (MS-7E07) | RGB strip header 1, Addressable header 1, Addressable header 2, Addressable header 3 |
| PRO Z790-P WIFI DDR4 (MS-7E06) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| PRO Z790-VC WIFI (MS-7D33) | RGB strip header 1, Addressable header 1 |
| Z790 GAMING PRO WIFI (MS-7D93) | RGB strip header 1, Addressable header 1, Addressable header 2, Board lights |

</details>

## LGA 1200: Intel Core 10th and 11th gen

### Gigabyte LGA 1200

<details>
<summary>62 models</summary>

| Model | Lights you can set |
| --- | --- |
| B460 AORUS PRO AC | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, PCI-E light, RGB strip header 2 |
| B460M AORUS ELITE | Addressable header 1, Addressable header 2, RGB strip header 1, PCI-E light, RGB strip header 2 |
| B460M AORUS PRO | Addressable header 1, Addressable header 2, RGB strip header 1, PCI-E light, RGB strip header 2 |
| B460M DS3H AC | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| B460M DS3H V2 | Addressable header 1, RGB strip header 1 |
| B560 AORUS PRO AX | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, PCI-E light, RGB strip header 2 |
| B560 DS3H AC-Y1 | Addressable header 1, RGB strip header 1 |
| B560 HD3 | Addressable header, RGB strip header, PCI-E light |
| B560I AORUS PRO AX | Addressable header, Board edge (Top), Board edge (Top Middle), Board edge (Bottom Middle), Board edge (Bottom), RGB strip header |
| B560M AORUS ELITE | Addressable header 1, Addressable header 2, RGB strip header 1, PCI-E light, RGB strip header 2 |
| B560M AORUS PRO | Addressable header 1, Addressable header 2, RGB strip header 1, PCI-E light, RGB strip header 2 |
| B560M AORUS PRO AX | Addressable header 1, Addressable header 2, RGB strip header 1, PCI-E light, RGB strip header 2 |
| B560M D2V | Addressable header, RGB strip header, PCI-E light |
| B560M D3H | Addressable header, RGB strip header, PCI-E light |
| B560M DS3H | Addressable header, RGB strip header, PCI-E light |
| B560M DS3H AC | Addressable header, RGB strip header, PCI-E light |
| B560M DS3H PLUS | Addressable header, RGB strip header, PCI-E light |
| B560M DS3H V2 | Addressable header, RGB strip header, PCI-E light |
| B560M GAMING HD | Addressable header, RGB strip header, PCI-E light |
| B560M H | Addressable header, RGB strip header, PCI-E light |
| B560M POWER | Addressable header, RGB strip header, PCI-E light |
| H470 AORUS PRO AX | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, PCI-E light, RGB strip header 2 |
| H470 HD3 | Addressable header 1, Addressable header 2, RGB strip header |
| H470I AORUS PRO AX | Addressable header, Board edge, RGB strip header |
| H470M DS3H | Addressable header 1, RGB strip header 1 |
| W480 VISION D | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z490 AORUS ELITE | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, PCI-E light, RGB strip header 2 |
| Z490 AORUS ELITE AC | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, PCI-E light, RGB strip header 2 |
| Z490 AORUS MASTER | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Chipset, RGB strip header 2 |
| Z490 AORUS MASTER WF | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Chipset, RGB strip header 2 |
| Z490 AORUS PRO AX | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, PCI-E light, RGB strip header 2 |
| Z490 AORUS ULTRA | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Chipset, RGB strip header 2 |
| Z490 AORUS ULTRA-GU | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Chipset, RGB strip header 2 |
| Z490 AORUS XTREME | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z490 AORUS XTREME WF | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z490 GAMING X | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z490 GAMING X AX | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z490 UD | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z490 UD AC | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z490 VISION D | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Chipset, RGB strip header 2 |
| Z490 VISION G | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, RGB strip header 2 |
| Z490I AORUS ULTRA | Addressable header, Board edge, RGB strip header |
| Z490M | Addressable header 1, RGB strip header 1 |
| Z490M GAMING X | Addressable header 1, Addressable header 2, RGB strip header 1, PCI-E light, RGB strip header 2 |
| Z590 AORUS ELITE | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, PCI-E light, RGB strip header 2 |
| Z590 AORUS ELITE AX | Addressable header 1, Addressable header 2, RGB strip header 1, CPU cooler header, PCI-E light, RGB strip header 2 |
| Z590 AORUS MASTER | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Chipset, RGB strip header 2 |
| Z590 AORUS PRO AX | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, PCI-E light, RGB strip header 2 |
| Z590 AORUS TACHYON | Addressable header 1, Addressable header 2, RGB strip header 1, Chipset, RGB strip header 2 |
| Z590 AORUS ULTRA | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, RGB strip header 2 |
| Z590 AORUS XTREME | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, Chipset, RGB strip header 2 |
| Z590 AORUS XTREME WB | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z590 D | Addressable header 1, RGB strip header 1 |
| Z590 GAMING X | Addressable header 1, Addressable header 2, RGB strip header 1, Board edge (Top), Board edge (Top Middle), RGB strip header 2 |
| Z590 UD | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z590 UD AC | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| Z590 VISION D | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, RGB strip header 2 |
| Z590 VISION G | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, RGB strip header 2 |
| Z590I AORUS ULTRA | Addressable header, Board edge (Top), Board edge (Top Middle), Board edge (Bottom Middle), Board edge (Bottom), RGB strip header |
| Z590I VISION D | Addressable header, RGB strip header |
| Z590M | Addressable header 1, Addressable header 2, RGB strip header 1, PCI-E light, RGB strip header 2 |
| Z590M GAMING X | Addressable header 1, Addressable header 2, RGB strip header 1, PCI-E light, RGB strip header 2 |

</details>

### MSI LGA 1200

<details>
<summary>23 models</summary>

| Model | Lights you can set |
| --- | --- |
| B460M PRO-VDH WIFI (MS-7C83) | RGB strip header 1, Addressable header 1 |
| MAG B460 TOMAHAWK (MS-7C81) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2, Board lights |
| MAG B460M MORTAR WIFI (MS-7C82) | RGB strip header 1, Addressable header 1 |
| MAG B560 TOMAHAWK WIFI (MS-7D15) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2, Board lights |
| MAG B560M MORTAR (MS-7D17) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| MAG B560M PRO (MS-7D20) | RGB strip header 1, Addressable header 1 |
| MAG B560M PRO-VDH (MS-7D18) | RGB strip header 1, Addressable header 1 |
| MAG Z490 TOMAHAWK (MS-7C80) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2, Board lights |
| MAG Z590 TOMAHAWK (MS-7D08) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2, Board lights |
| MEG Z490 ACE (MS-7C71) | RGB strip header 1, Addressable header 1, Addressable header 2, Board light 1, Board lights |
| MEG Z490I UNIFY (MS-7C77) | Addressable header 1, Addressable header 2 |
| MEG Z590 UNIFY-X (MS-7D38) | RGB strip header 1, Addressable header 1, Addressable header 2 |
| MPG B460I GAMING EDGE (MS-7C86) | RGB strip header 1, Addressable header 1 |
| MPG B560I GAMING EDGE WIFI (MS-7D19) | RGB strip header 1, Addressable header 1 |
| MPG Z490 GAMING CARBON WIFI (MS-7C73) | RGB strip header 1, Addressable header 1, Addressable header 2, Board light 1, Board lights |
| MPG Z490 GAMING EDGE WIFI (MS-7C79) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2, Board lights |
| MPG Z490 GAMING PLUS (MS-7C75) | RGB strip header 1, Addressable header 1, Addressable header 2, Board lights |
| MPG Z490M GAMING EDGE (MS-7C76) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2, Board lights |
| MPG Z590 GAMING EDGE WIFI (MS-7D07) | RGB strip header 1, RGB strip header 2, Addressable header 1, Addressable header 2, Board light 1, Board lights |
| MPG Z590 GAMING FORCE (MS-7D06) | RGB strip header 1, Addressable header 1, Addressable header 2, Board light 1, Board lights |
| MPG Z590 GODLIKE (MS-7D03) | RGB strip header 1, Addressable header 1, Addressable header 2, Board light 1, Board light 2 |
| Z490 PLUS (MS-7C98) | RGB strip header 1, Addressable header 1 |
| Z590-A PRO WIFI (MS-7D09) | RGB strip header 1, Addressable header 1, Addressable header 2 |

</details>

## LGA 1151: Intel Core 6th to 9th gen

### Gigabyte LGA 1151

<details>
<summary>11 models</summary>

| Model | Lights you can set |
| --- | --- |
| B365M DS3H WIFI | Addressable headers, RGB strip header |
| Z390 AORUS ELITE-CF | Addressable headers, I/O cover, RAM light, Chipset, PCI-E light, RGB strip headers |
| Z390 AORUS MASTER G2 EDITION | Addressable headers, I/O cover, XMP logo, Chipset, PCI-E light, RGB strip headers |
| Z390 AORUS MASTER-CF | Addressable headers, I/O cover, XMP logo, Chipset, PCI-E light, RGB strip headers |
| Z390 AORUS PRO WIFI-CF | Addressable headers, I/O cover, RAM light, Chipset, PCI-E light, RGB strip headers |
| Z390 AORUS PRO-CF | Addressable headers, I/O cover, RAM light, Chipset, PCI-E light, RGB strip headers |
| Z390 AORUS ULTRA-CF | Addressable headers, I/O cover, XMP logo, Chipset, AMP UP logo, RGB strip headers |
| Z390 AORUS XTREME WATERFORCE-CF | Addressable headers, I/O cover, XMP logo, XTREME logo, ESS logo, RGB strip headers, Chipset, Board edge |
| Z390 AORUS XTREME WATERFORCE5G-CF | Addressable headers, I/O cover, XMP logo, XTREME logo, ESS logo, RGB strip headers, Chipset, Board edge |
| Z390 AORUS XTREME-CF | Addressable headers, I/O cover, XMP logo, XTREME logo, ESS logo, RGB strip headers, Chipset, Board edge |
| Z390 I AORUS PRO WIFI-CF | Addressable header 1, Addressable header 2, Board edge, RGB strip header |

</details>

### MSI LGA 1151

<details>
<summary>5 models</summary>

| Model | Lights you can set |
| --- | --- |
| MAG B365M MORTAR (MS-7C67) | RGB strip header 1, Addressable header 1 |
| MAG Z390 TOMAHAWK (MS-7B18) | RGB strip header 1, RGB strip header 2, Addressable header 1, Board lights |
| MEG Z390 ACE (MS-7B12) | RGB strip header 1, RGB strip header 2, Addressable header 1, Board lights |
| MPG Z390 GAMING PRO CARBON (MS-7B17) | RGB strip header 1, RGB strip header 2, Addressable header 1, Board lights |
| MPG Z390M GAMING EDGE AC (MS-7B50) | RGB strip header 1, RGB strip header 2, Addressable header 1, Board lights |

</details>

## LGA 2066

### Gigabyte LGA 2066

<details>
<summary>4 models</summary>

| Model | Lights you can set |
| --- | --- |
| X299 AORUS MASTER | Addressable headers, I/O cover, Chipset, PCI-E light, RGB strip headers |
| X299X AORUS MASTER | Addressable header 1, Addressable header 2, I/O cover, PCI-E light, RGB strip headers |
| X299X AORUS XTREME WF | Addressable headers, I/O cover, Board edge, CPU cooler header, PCI-E light, RGB strip headers |
| X299X DESIGNARE 10G | Addressable header 1, Addressable header 2, I/O cover, RGB strip headers |

</details>

## LGA 3647

### Gigabyte LGA 3647

<details>
<summary>1 model</summary>

| Model | Lights you can set |
| --- | --- |
| C621 AORUS XTREME | Addressable headers, RGB strip headers |

</details>

## sTR5

### Gigabyte sTR5

<details>
<summary>2 models</summary>

| Model | Lights you can set |
| --- | --- |
| TRX50 AERO D | Addressable headers 1 and 3, Addressable header 2, RGB strip header |
| TRX50 AI TOP | Addressable header 1, Addressable header 2, Addressable header 3, RGB strip header |

</details>

## sTRX4

### Gigabyte sTRX4

<details>
<summary>4 models</summary>

| Model | Lights you can set |
| --- | --- |
| TRX40 AORUS MASTER | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, RGB strip header 2 |
| TRX40 AORUS PRO WIFI | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, PCI-E light, RGB strip header 2 |
| TRX40 AORUS XTREME | Addressable header 1, Addressable header 2, RGB strip header 1, RGB strip header 2 |
| TRX40 DESIGNARE | Addressable header 1, Addressable header 2, I/O cover, RGB strip header 1, RGB strip header 2 |

</details>

### MSI sTRX4

<details>
<summary>2 models</summary>

| Model | Lights you can set |
| --- | --- |
| CREATOR TRX40 (MS-7C59) | RGB strip header 1, Addressable header 1, Addressable header 2, Board light 1 |
| TRX40-A PRO (MS-7C60) | RGB strip header 1, Addressable header 1, Addressable header 2 |

</details>

## TR4

### MSI TR4

<details>
<summary>1 model</summary>

| Model | Lights you can set |
| --- | --- |
| MEG X399 CREATION (MS-7B92) | RGB strip header 1, RGB strip header 2, Addressable header 1, Board lights |

</details>
