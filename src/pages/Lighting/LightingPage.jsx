import React from "react";
import { Stack, Tabs } from "@mantine/core";
import KeyboardControls from "../../components/KeyboardControls";
import KeyPainter from "../../components/KeyPainter";
import MouseLighting from "../../components/MouseLighting";
import { emptyReading } from "../../devices";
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
export default function LightingPage({
  config,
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
  const own = tabs.filter((t) => parts[t.id]);
  // Sync needs something to sync.
  const shown = tabs.filter(
    ({ id }) =>
      parts[id] ||
      id === "devices" ||
      (id === "ram" && memory) ||
      (id === "sync" && (own.length || config.devices_rgb)),
  );
  return (
    <>
      <Tabs
        value={shown.some((t) => t.id === tab) ? tab : shown[0].id}
        onChange={setTab}
        keepMounted={false}
      >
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
            save={save}
            parts={parts}
            snapshot={snapshot}
          />
        </Tabs.Panel>
        <Tabs.Panel value="keyboard">
          <Stack gap="md">
            <KeyboardControls
              config={config}
              save={save}
              saveToKeyboard={saveToKeyboard}
            />
            {config.kb_effect === "perkey" && (
              <KeyPainter config={config} save={save} />
            )}
          </Stack>
        </Tabs.Panel>
        <Tabs.Panel value="mouse">
          <MouseLighting
            key={config.profile}
            write={write}
            config={config}
            save={save}
          />
        </Tabs.Panel>
        <Tabs.Panel value="board">
          <BoardLighting
            config={config}
            save={save}
            board={snapshot.board || emptyReading}
            zones={parts.board?.zones.slice(0, config.zones.length)}
          />
        </Tabs.Panel>
        <Tabs.Panel value="gpu">
          <GpuLighting
            config={config}
            save={save}
            gpu={snapshot.gpu || emptyReading}
            card={parts.gpu}
          />
        </Tabs.Panel>
        <Tabs.Panel value="ram">
          <RamLighting
            first={memory}
            config={config}
            save={save}
            persist={persist}
            call={call}
            ask={ask}
          />
        </Tabs.Panel>
        <Tabs.Panel value="devices">
          <OtherLighting
            config={config}
            save={save}
            snapshot={snapshot}
            call={call}
          />
        </Tabs.Panel>
      </Tabs>
    </>
  );
}
