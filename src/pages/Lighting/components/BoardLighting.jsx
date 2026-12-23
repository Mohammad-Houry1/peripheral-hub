import React from "react";
import { Stack } from "@mantine/core";
import Panel from "../../../components/Panel";
import SectionTitle from "../../../components/SectionTitle";
import SwitchRow from "../../../components/SwitchRow";
import { withZone } from "../../../lighting";
import ZonePicker from "./ZonePicker";

export default function BoardLighting({ config, save, board, zones }) {
  return (
    <Stack gap="md">
      <Panel>
        <SectionTitle
          title="Motherboard lighting"
          description="Case fans and strips plugged into the motherboard, and the board's own lights."
        />
        <SwitchRow
          name="Control these lights"
          aria-label="Control motherboard lights"
          hint="While the app runs, it sends each zone's color to the motherboard. Nothing is saved to the board. Turning this off leaves the last colors on until the PC restarts or another app changes them."
          text={config.board_rgb || !board.present ? board.status : "Off"}
          checked={config.board_rgb}
          onChange={(on) =>
            save(
              { ...config, board_rgb: on },
              on ? "Motherboard lighting on" : "Motherboard lighting off",
            )
          }
        />
      </Panel>
      {config.board_rgb && zones.length > 0 && (
        <ZonePicker
          config={config}
          lights={zones.map((name, i) => ({ name, zone: config.zones[i] }))}
          onSave={(i, part) => save(withZone(config, i, part), "")}
        />
      )}
    </Stack>
  );
}
