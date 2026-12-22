import React from "react";
import { Alert, Button, Group } from "@mantine/core";
import { CircleAlert } from "lucide-react";
import LookControls from "../../../components/LookControls";
import Panel from "../../../components/Panel";
import SectionTitle from "../../../components/SectionTitle";
import {
  kbEffectGroups,
  sharedLook,
  withShared,
  withZone,
} from "../../../lighting";
import SyncRow from "./SyncRow";
import css from "../../../App.module.css";

export default function SyncPanel({ config, save, parts }) {
  const { board_rgb, gpu, gpu_rgb, keyboard_rgb, sync_mouse, zones } = config;
  const all = (on) =>
    save(
      {
        ...config,
        keyboard_rgb: (on && !!parts.keyboard) || keyboard_rgb,
        sync_mouse: on && !!parts.mouse,
        board_rgb: (on && !!parts.board) || board_rgb,
        zones: zones.map((z) => ({ ...z, sync: on })),
        gpu_rgb: (on && !!parts.gpu) || gpu_rgb,
        gpu: { ...gpu, sync: on },
      },
      on ? "Everything synced" : "Sync off",
    );
  const boardZones = parts.board?.zones.slice(0, zones.length) ?? [];
  const synced =
    (keyboard_rgb || !parts.keyboard) &&
    (sync_mouse || !parts.mouse) &&
    ((gpu_rgb && gpu.sync) || !parts.gpu) &&
    ((board_rgb && zones.every((z) => z.sync)) || !parts.board);
  const followers =
    +sync_mouse +
    +(gpu_rgb && gpu.sync) +
    (board_rgb ? zones.filter((z) => z.sync).length : 0);
  const painted = config.kb_effect === "perkey";
  return (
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
        <p className={css.note}>
          Your painted keys show on the keyboard only. Picking a color here
          covers them; choose Per-key to bring them back.
        </p>
      )}
      <div className={css.subsection}>
        <SectionTitle
          title="What follows it"
          action={
            <Group gap="sm">
              <Button color="lime" disabled={synced} onClick={() => all(true)}>
                Sync all
              </Button>
              <Button
                variant="default"
                disabled={!followers}
                onClick={() => all(false)}
              >
                Unsync all
              </Button>
            </Group>
          }
        />
        {parts.keyboard && (
          <SyncRow
            name="Keyboard"
            text={
              keyboard_rgb
                ? "Changes live while the app runs."
                : "Off, so it shows the lighting saved on the keyboard."
            }
            checked={keyboard_rgb}
            onChange={(e) =>
              save({ ...config, keyboard_rgb: e.currentTarget.checked }, "")
            }
          />
        )}
        {parts.mouse && (
          <SyncRow
            name="Mouse"
            text="Uses its closest built-in effect. Every change is saved to the mouse's memory."
            checked={sync_mouse}
            onChange={(e) =>
              save({ ...config, sync_mouse: e.currentTarget.checked }, "")
            }
          />
        )}
        {parts.gpu && (
          <SyncRow
            name="Graphics card"
            text="One color at a time."
            checked={gpu_rgb && gpu.sync}
            onChange={(e) => {
              const sync = e.currentTarget.checked;
              save(
                { ...config, gpu_rgb: gpu_rgb || sync, gpu: { ...gpu, sync } },
                "",
              );
            }}
          />
        )}
        {parts.board && !board_rgb && (
          <Alert mt="sm" color="gray" icon={<CircleAlert size={18} />}>
            Turn on motherboard lighting in the Motherboard tab to sync these,
            or use Sync all.
          </Alert>
        )}
        {boardZones.map(({ name, hint }, i) => (
          <SyncRow
            key={name}
            name={name}
            text={hint}
            disabled={!board_rgb}
            checked={board_rgb && zones[i].sync}
            onChange={(e) =>
              save(withZone(config, i, { sync: e.currentTarget.checked }), "")
            }
          />
        ))}
      </div>
    </Panel>
  );
}
