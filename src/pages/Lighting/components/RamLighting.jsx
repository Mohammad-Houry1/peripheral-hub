import React, { useEffect, useState } from "react";
import { Button, Stack } from "@mantine/core";
import { ExternalLink } from "lucide-react";
import { api } from "../../../api";
import Panel from "../../../components/Panel";
import Row from "../../../components/Row";
import SectionTitle from "../../../components/SectionTitle";
import SwitchRow from "../../../components/SwitchRow";
import { lookOf, withLook } from "../../../lighting";
import ZoneEditor from "./ZoneEditor";

// `first` is how the memory was when the app opened: { name, driver, running, app }.
export default function RamLighting({
  first,
  config,
  save,
  persist,
  call,
  ask,
}) {
  const [ram, setRam] = useState(first);
  const [starting, setStarting] = useState(false);
  const on = config.ram_rgb;
  useEffect(() => {
    let open = true;
    const read = () =>
      api.memory().then(
        (now) => open && now && setRam(now),
        () => {}, // The next one may work.
      );
    read();
    const timer = setInterval(read, 3000);
    return () => {
      open = false;
      clearInterval(timer);
    };
  }, [on]);
  const set = (ram_rgb) => persist(() => ({ ram_rgb }), true);
  const start = async (fn) => {
    setStarting(true);
    await call(async () => {
      await fn();
      setRam(await api.memory());
    }, "RAM lighting on");
    setStarting(false);
  };
  const turn = (next) =>
    next
      ? ask({
          title: "Control the lights on your RAM?",
          body: "Windows then asks for administrator permission, now and each time the app starts. Close the RAM maker's app first, and don't light the RAM with your motherboard's app at the same time. HyperX and older Corsair kits keep the last look, others forget it. This is new and nobody has tried it on real RAM yet. If something looks wrong, turn it off and restart the PC.",
          action: () =>
            start(async () => {
              await set(true);
              try {
                await api.startMemory();
              } catch (e) {
                await set(false);
                throw e;
              }
            }),
        })
      : call(() => set(false), "RAM lighting off");
  return (
    <Stack gap="md">
      <Panel>
        <SectionTitle
          title="RAM lighting"
          description={`The lights on your ${ram.name}, if it has any.`}
        />
        {!ram.driver && (
          <Row
            name="Needs the PawnIO driver"
            text="It's free, and only a driver can reach the RAM. FACEIT's anti-cheat blocks it, so don't install it if you play there."
          >
            <Button
              variant="default"
              leftSection={<ExternalLink size={16} />}
              onClick={() => call(() => api.open("pawnio"))}
            >
              Get PawnIO
            </Button>
          </Row>
        )}
        <SwitchRow
          name="Control these lights"
          aria-label="Control RAM lights"
          text={
            !on
              ? "Off"
              : ram.app
                ? `Paused: ${ram.app} is running`
                : ram.running
                  ? "On"
                  : "Waiting for your OK"
          }
          checked={on}
          disabled={starting || (!on && !ram.driver)}
          onChange={turn}
        />
        {on && ram.driver && !ram.running && (
          <Row
            name="Windows needs your OK"
            text="It asks each time the app starts. Until then the RAM shows its own lights."
          >
            <Button loading={starting} onClick={() => start(api.startMemory)}>
              Continue
            </Button>
          </Row>
        )}
      </Panel>
      {on && (
        <ZoneEditor
          name="RAM"
          config={config}
          zone={lookOf(config, "RAM")}
          onSave={(part) => save(withLook(config, "RAM", part), "")}
        />
      )}
    </Stack>
  );
}
