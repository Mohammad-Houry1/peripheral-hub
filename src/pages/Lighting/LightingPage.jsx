import React from "react";
import { Stack, Tabs } from "@mantine/core";
import KeyboardControls from "../../components/KeyboardControls";
import KeyPainter from "../../components/KeyPainter";
import LightBar from "../../components/LightBar";
import MouseLighting from "../../components/MouseLighting";
import { defaultConfig, emptyReading, withDefaultLook } from "../../devices";
import { defaultZone, liveDevices, withLook } from "../../lighting";
import BoardLighting from "./components/BoardLighting";
import GpuLighting from "./components/GpuLighting";
import OtherLighting from "./components/OtherLighting";
import RamLighting from "./components/RamLighting";
import SyncPanel from "./components/SyncPanel";

const tabs = [
  { id: "sync", label: "Sync" },
  { id: "keyboard", label: "Keyboard" },
  { id: "mouse", label: "Mouse" },
  { id: "board", label: "Motherboard" },
  { id: "gpu", label: "Graphics card" },
  { id: "ram", label: "RAM" },
  { id: "devices", label: "Other devices" },
];
// Everything but the mouse is set in `light`, a draft of the settings, until it's applied.
export default function LightingPage({
  light,
  config: applied,
  save,
  write,
  saveToKeyboard,
  parts,
  snapshot,
  tab,
  setTab,
  call,
  memory,
  persist,
  ask,
}) {
  const { config, edit } = light;
  const own = tabs.filter((t) => parts[t.id]);
  // Sync needs something to sync.
  const shown = tabs.filter(
    ({ id }) =>
      parts[id] ||
      id === "devices" ||
      (id === "ram" && memory) ||
      (id === "sync" && (own.length || config.devices_rgb)),
  );
  const at = shown.some((t) => t.id === tab) ? tab : shown[0].id;
  // Each tab's own lights at their defaults.
  const live = liveDevices(snapshot);
  const resets = {
    sync: withDefaultLook(config),
    keyboard: { ...withDefaultLook(config), keys: {} },
    board: { ...config, zones: defaultConfig.zones },
    gpu: { ...config, gpu: defaultConfig.gpu },
    ram: config.ram_rgb && withLook(config, "RAM", defaultZone),
    devices:
      live.length > 0 &&
      live.reduce((c, name) => withLook(c, name, defaultZone), config),
  };
  return (
    <>
      <Tabs value={at} onChange={setTab} keepMounted={false}>
        <Tabs.List mb="md">
          {shown.map(({ id, label }) => (
            <Tabs.Tab key={id} value={id}>
              {label}
            </Tabs.Tab>
          ))}
        </Tabs.List>
        <Tabs.Panel value="sync">
          <SyncPanel
            config={config}
            save={edit}
            parts={parts}
            snapshot={snapshot}
          />
        </Tabs.Panel>
        <Tabs.Panel value="keyboard">
          <Stack gap="md">
            <KeyboardControls
              config={config}
              save={edit}
              unsaved={light.changed}
              saveToKeyboard={saveToKeyboard}
            />
            {config.kb_effect === "perkey" && (
              <KeyPainter config={config} save={edit} />
            )}
          </Stack>
        </Tabs.Panel>
        <Tabs.Panel value="mouse">
          <MouseLighting
            key={applied.profile}
            write={write}
            config={applied}
            save={save}
          />
        </Tabs.Panel>
        <Tabs.Panel value="board">
          <BoardLighting
            config={config}
            save={edit}
            board={snapshot.board || emptyReading}
            zones={parts.board?.zones.slice(0, config.zones.length)}
          />
        </Tabs.Panel>
        <Tabs.Panel value="gpu">
          <GpuLighting
            config={config}
            save={edit}
            gpu={snapshot.gpu || emptyReading}
            card={parts.gpu}
          />
        </Tabs.Panel>
        <Tabs.Panel value="ram">
          <RamLighting
            first={memory}
            config={config}
            save={edit}
            persist={persist}
            call={call}
            ask={ask}
          />
        </Tabs.Panel>
        <Tabs.Panel value="devices">
          <OtherLighting
            config={config}
            save={edit}
            snapshot={snapshot}
            call={call}
          />
        </Tabs.Panel>
      </Tabs>
      <LightBar light={light} reset={resets[at]} />
    </>
  );
}
