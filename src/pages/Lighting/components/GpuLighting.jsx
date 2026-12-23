import React from "react";
import { Stack } from "@mantine/core";
import Panel from "../../../components/Panel";
import SectionTitle from "../../../components/SectionTitle";
import SwitchRow from "../../../components/SwitchRow";
import { zoneEffects } from "../../../lighting";
import ZoneEditor from "./ZoneEditor";

export default function GpuLighting({ config, save, gpu, card }) {
  // Only cards that keep every change in their memory have a list of effects.
  const saves = card.effects?.length > 0;
  return (
    <Stack gap="md">
      <Panel>
        <SectionTitle
          title="Graphics card lighting"
          description={`The light on your ${card.brand} ${card.name}. ${
            saves
              ? "It keeps every change in its own memory, so the app only sends a new look, and the card plays it by itself."
              : "It shows one color at a time."
          }`}
        />
        <SwitchRow
          name="Control these lights"
          aria-label="Control graphics card lights"
          hint={
            saves
              ? "Turning this off leaves the last look on until another app changes it."
              : "While the app runs, it sends the color to the card. Nothing is saved to the card. Turning this off leaves the last color on until the PC restarts or another app changes it."
          }
          text={config.gpu_rgb ? gpu.status : "Off"}
          checked={config.gpu_rgb}
          onChange={(on) =>
            save(
              { ...config, gpu_rgb: on },
              on ? "Graphics card lighting on" : "Graphics card lighting off",
            )
          }
        />
      </Panel>
      {config.gpu_rgb && (
        <ZoneEditor
          name="Graphics card"
          config={config}
          zone={config.gpu}
          effects={
            saves
              ? zoneEffects.filter((e) => card.effects.includes(e.value))
              : zoneEffects
          }
          onSave={(part) =>
            save({ ...config, gpu: { ...config.gpu, ...part } }, "")
          }
        />
      )}
    </Stack>
  );
}
