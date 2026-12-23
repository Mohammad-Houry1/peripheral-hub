import React from "react";
import { Button, Stack } from "@mantine/core";
import { ExternalLink } from "lucide-react";
import { api } from "../../../api";
import Panel from "../../../components/Panel";
import Row from "../../../components/Row";
import SectionTitle from "../../../components/SectionTitle";
import SwitchRow from "../../../components/SwitchRow";
import { liveDevices, lookOf, withLook } from "../../../lighting";
import ZonePicker from "./ZonePicker";

export default function OtherLighting({ config, save, snapshot, call }) {
  const on = config.devices_rgb;
  const live = liveDevices(snapshot);
  const others = (snapshot.devices ?? []).filter((d) => d.status !== "On");
  return (
    <Stack gap="md">
      <Panel>
        <SectionTitle
          title="Other keyboards, mice and headsets"
          description="Lights of ASUS, Corsair, HyperX, Logitech, Razer and SteelSeries devices. Nothing is saved on them."
          action={
            <Button
              variant="default"
              leftSection={<ExternalLink size={16} />}
              onClick={() => call(() => api.open("supported"))}
            >
              Supported models
            </Button>
          }
        />
        <SwitchRow
          name="Control these lights"
          aria-label="Control these lights"
          text="Close the maker's own app first. While it runs, its devices are left alone."
          checked={on}
          onChange={(devices_rgb) =>
            save(
              { ...config, devices_rgb },
              devices_rgb
                ? "Other devices' lighting on"
                : "Other devices' lighting off",
            )
          }
        />
        {others.map((d) => (
          <Row key={d.name} name={d.name} text={d.status} />
        ))}
        {!live.length && !others.length && (
          <Row
            text={
              on
                ? "None found. Plug one in and press Refresh."
                : "None found yet. Logitech devices show up after you turn this on."
            }
          />
        )}
      </Panel>
      {on && live.length > 0 && (
        <ZonePicker
          config={config}
          lights={live.map((name) => ({ name, zone: lookOf(config, name) }))}
          onSave={(i, part) => save(withLook(config, live[i], part), "")}
        />
      )}
    </Stack>
  );
}
