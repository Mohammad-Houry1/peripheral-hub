# Supported RAM

<!-- Made by tools/support-pages.mjs from support/. Change the lists there, not this page. -->

[← All supported hardware](README.md)

Lights on memory sticks are an extra that is off until you turn it on. The app finds out which kit you have, and never touches sticks of other makers.

| Brand | Lines | Notes |
| --- | --- | --- |
| Corsair | Vengeance RGB PRO, PRO SL, RS, SHUGO and DDR5, Dominator Platinum and Titanium RGB | Older sticks (Vengeance RGB and those with old firmware) keep each look, see below |
| Kingston | FURY Beast RGB and Renegade RGB, DDR4 and DDR5 | Animated effects move slowly |
| HyperX | Fury RGB and Predator RGB, DDR4 | Keep each look, see below. Turn it on only if your kit has lights: its chip can't say what it is |
| G.Skill, XPG, TEAMGROUP, GeIL | RGB kits with ENE's light chip, like most Trident Z | The chip says how many lights it has |

None has been tested with this app yet. If you have one, please [say how it went](https://github.com/Mohammad-Houry1/peripheral-hub/issues).

## What it takes

1. **The PawnIO driver.** Only a driver can reach the memory. It's free: [pawnio.eu](https://pawnio.eu/). **FACEIT's anti-cheat blocks it, so don't install it if you play there.**
2. **Your OK.** Windows asks for administrator permission each time the app starts lighting the memory.
3. **An Intel or AMD desktop board.** Boards for Intel's X299 aren't supported.

Close the maker's app first (iCUE, FURY CTRL, NGENUITY, Trident Z Lighting Control, XPG PRIME), and don't light the RAM with your motherboard's app at the same time.

## Sticks that keep each look

HyperX kits and older Corsair sticks save the look you pick, or may do so. The app only sends them one when it changed, and they play it by themselves: a steady color, breathing or color cycle. The first Vengeance RGB sticks only show steady colors. Nothing is saved on the other kits.
