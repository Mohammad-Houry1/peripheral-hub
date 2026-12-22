import React from "react";
import { Stack, Tabs } from "@mantine/core";
import {
  CircuitBoard,
  Keyboard,
  Microchip,
  Mouse,
  RefreshCw,
} from "lucide-react";
import KeyboardControls from "../../components/KeyboardControls";
import KeyPainter from "../../components/KeyPainter";
import MouseLighting from "../../components/MouseLighting";
import NoDevices from "../../components/NoDevices";
import PageHeading from "../../components/PageHeading";
import BoardLighting from "./components/BoardLighting";
import GpuLighting from "./components/GpuLighting";
import SyncPanel from "./components/SyncPanel";

const tabs = [
  { id: "keyboard", label: "Keyboard", Icon: Keyboard },
  { id: "mouse", label: "Mouse", Icon: Mouse },
  { id: "board", label: "Motherboard", Icon: CircuitBoard },
  { id: "gpu", label: "Graphics card", Icon: Microchip },
];
export default function LightingPage({
  config,
  save,
  write,
  saveToKeyboard,
  parts,
  board,
  gpu,
  tab,
  setTab,
}) {
  const shown = tabs.filter((t) => parts[t.id]);
  return (
    <>
      <PageHeading
        title="Lighting studio"
        description="One look for everything, or each part on its own."
      />
      {shown.length ? (
        <Tabs
          value={parts[tab] ? tab : "sync"}
          onChange={setTab}
          color="lime"
          keepMounted={false}
        >
          <Tabs.List mb="lg">
            <Tabs.Tab value="sync" leftSection={<RefreshCw size={16} />}>
              Sync
            </Tabs.Tab>
            {shown.map(({ id, label, Icon }) => (
              <Tabs.Tab key={id} value={id} leftSection={<Icon size={16} />}>
                {label}
              </Tabs.Tab>
            ))}
          </Tabs.List>
          <Tabs.Panel value="sync">
            <SyncPanel config={config} save={save} parts={parts} />
          </Tabs.Panel>
          <Tabs.Panel value="keyboard">
            <Stack gap="lg">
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
            <MouseLighting write={write} config={config} save={save} />
          </Tabs.Panel>
          <Tabs.Panel value="board">
            <BoardLighting
              config={config}
              save={save}
              board={board}
              zones={parts.board?.zones.slice(0, config.zones.length)}
            />
          </Tabs.Panel>
          <Tabs.Panel value="gpu">
            <GpuLighting
              config={config}
              save={save}
              gpu={gpu}
              card={parts.gpu}
            />
          </Tabs.Panel>
        </Tabs>
      ) : (
        <NoDevices
          title={
            Object.keys(parts).length
              ? "None of your devices have lights the app can control"
              : undefined
          }
        />
      )}
    </>
  );
}
