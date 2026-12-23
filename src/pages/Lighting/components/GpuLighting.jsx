import React from "react";
import { Stack } from "@mantine/core";
import Panel from "../../../components/Panel";
import SectionTitle from "../../../components/SectionTitle";
import SwitchRow from "../../../components/SwitchRow";
import ZoneEditor from "./ZoneEditor";

export default function GpuLighting({ config, save, gpu, card }) {
  return (
    <Stack gap="md">
      <Panel>
        <SectionTitle
          title="Graphics card lighting"
          description={`The light on your ${card.brand} ${card.name}. It shows one color at a time.`}
        />
        <SwitchRow
          name="Control these lights"
          aria-label="Control graphics card lights"
          hint="While the app runs, it sends the color to the card through NVIDIA's driver. Nothing is saved to the card. Turning this off leaves the last color on until the PC restarts or another app changes it."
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
          onSave={(part) =>
            save({ ...config, gpu: { ...config.gpu, ...part } }, "")
          }
        />
      )}
    </Stack>
  );
}
