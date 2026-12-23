import React from "react";
import { Button, Group, Stack } from "@mantine/core";
import LookControls from "../../../components/LookControls";
import Panel from "../../../components/Panel";
import Row from "../../../components/Row";
import SectionTitle from "../../../components/SectionTitle";
import SwitchRow from "../../../components/SwitchRow";
import {
  kbEffectGroups,
  liveDevices,
  lookOf,
  sharedLook,
  withLook,
  withShared,
  withZone,
} from "../../../lighting";

export default function SyncPanel({ config, save, parts, snapshot }) {
  const others = [...liveDevices(snapshot), ...(config.ram_rgb ? ["RAM"] : [])];
  const { board_rgb, gpu, gpu_rgb, keyboard_rgb, sync_mouse } = config;
  const boardZones = parts.board?.zones ?? [];
  const zones = config.zones.slice(0, boardZones.length);
  const all = (on) =>
    save(
      {
        ...config,
        keyboard_rgb: (on && !!parts.keyboard) || keyboard_rgb,
        sync_mouse: on && !!parts.mouse,
        board_rgb: (on && !!parts.board) || board_rgb,
        zones: config.zones.map((z) => ({ ...z, sync: on })),
        gpu_rgb: (on && !!parts.gpu) || gpu_rgb,
        gpu: { ...gpu, sync: on },
        devices_rgb: (on && snapshot.devices?.length > 0) || config.devices_rgb,
        device_looks: others.reduce(
          (c, name) => withLook(c, name, { sync: on }),
          config,
        ).device_looks,
      },
      on ? "Everything synced" : "Sync off",
    );
  const synced =
    (keyboard_rgb || !parts.keyboard) &&
    (sync_mouse || !parts.mouse) &&
    ((gpu_rgb && gpu.sync) || !parts.gpu) &&
    (config.devices_rgb || !snapshot.devices?.length) &&
    others.every((name) => lookOf(config, name).sync) &&
    ((board_rgb && zones.every((z) => z.sync)) || !parts.board);
  const followers =
    +sync_mouse +
    +(gpu_rgb && gpu.sync) +
    others.filter((name) => lookOf(config, name).sync).length +
    (board_rgb ? zones.filter((z) => z.sync).length : 0);
  const painted = config.kb_effect === "perkey";
  return (
    <Stack gap="md">
      <Panel>
        <SectionTitle
          title="One look for everything"
          description="Pick a color or effect and every part switched on below changes right away."
        />
        <LookControls
          look={sharedLook(config)}
          source={config}
          effects={kbEffectGroups}
          onChange={(part) =>
            save(
              withShared(
                config,
                // Painted keys would hide a new color, so show it on all of them.
                painted && part.color ? { ...part, effect: "static" } : part,
              ),
              "",
            )
          }
        />
        {painted && (
          <Row text="Your painted keys show on the keyboard only. Picking a color here covers them; choose Per-key to bring them back." />
        )}
      </Panel>
      <Panel>
        <SectionTitle
          title="What follows it"
          action={
            <Group gap="xs">
              <Button
                variant="default"
                disabled={!followers}
                onClick={() => all(false)}
              >
                Unsync all
              </Button>
              <Button disabled={synced} onClick={() => all(true)}>
                Sync all
              </Button>
            </Group>
          }
        />
        {parts.keyboard && (
          <SwitchRow
            name="Keyboard"
            aria-label="Sync Keyboard"
            text={
              keyboard_rgb
                ? "Changes live while the app runs."
                : "Off, so it shows the lighting saved on the keyboard."
            }
            checked={keyboard_rgb}
            onChange={(on) => save({ ...config, keyboard_rgb: on }, "")}
          />
        )}
        {parts.mouse && (
          <SwitchRow
            name="Mouse"
            aria-label="Sync Mouse"
            text="Uses its closest built-in effect. Every change is saved to the mouse's memory."
            checked={sync_mouse}
            onChange={(on) => save({ ...config, sync_mouse: on }, "")}
          />
        )}
        {parts.gpu && (
          <SwitchRow
            name="Graphics card"
            aria-label="Sync Graphics card"
            text={
              parts.gpu.effects?.length
                ? "Plays its closest effect by itself. Every change is saved to the card's memory."
                : "One color at a time."
            }
            checked={gpu_rgb && gpu.sync}
            onChange={(sync) =>
              save(
                { ...config, gpu_rgb: gpu_rgb || sync, gpu: { ...gpu, sync } },
                "",
              )
            }
          />
        )}
        {parts.board && !board_rgb && (
          <Row
            name="Motherboard"
            text="To sync the lights below, turn on control in the Motherboard tab or use Sync all."
          />
        )}
        {boardZones.map((name, i) => (
          <SwitchRow
            key={name}
            name={name}
            aria-label={`Sync ${name}`}
            disabled={!board_rgb}
            checked={board_rgb && zones[i].sync}
            onChange={(sync) => save(withZone(config, i, { sync }), "")}
          />
        ))}
        {others.map((name) => (
          <SwitchRow
            key={name}
            name={name}
            aria-label={`Sync ${name}`}
            checked={lookOf(config, name).sync}
            onChange={(sync) => save(withLook(config, name, { sync }), "")}
          />
        ))}
      </Panel>
    </Stack>
  );
}
