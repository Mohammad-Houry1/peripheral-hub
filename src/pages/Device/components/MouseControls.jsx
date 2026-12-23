import React, { useState } from "react";
import {
  Button,
  ColorInput,
  Group,
  NumberInput,
  Select,
  Stack,
} from "@mantine/core";
import Panel from "../../../components/Panel";
import Row from "../../../components/Row";
import SectionTitle from "../../../components/SectionTitle";
import { hexRgb, rgbHex, swatches } from "../../../lighting";
import { mouseValues, same } from "../../../sent";

// The DPI stages and colors Glorious CORE showed on the owner's mouse.
const dpiDefaults = [
  { dpi: 400, color: "#ffa40d" },
  { dpi: 600, color: "#ba01ff" },
  { dpi: 800, color: "#26b4ff" },
  { dpi: 1000, color: "#ff2626" },
  { dpi: 1100, color: "#2ef6ca" },
  { dpi: 3200, color: "#18b30a" },
];
export default function MouseControls({ config, write }) {
  const [sent] = useState(() => mouseValues(config)),
    [stages, setStages] = useState(
      sent.Dpi?.stages.map((dpi, i) => ({
        dpi,
        color: rgbHex(sent.Dpi.colors[i]),
      })) ?? dpiDefaults,
    ),
    [stage, setStage] = useState(String(sent.Dpi?.active ?? 5)),
    [poll, setPoll] = useState(String(sent.Polling ?? 1000)),
    [debounce, setDebounce] = useState(sent.Debounce ?? 0),
    [sleep, setSleep] = useState(String(sent.Sleep ?? 5));
  const edit = (i, part) =>
    setStages((s) => s.map((x, j) => (i === j ? { ...x, ...part } : x)));
  const hex = /^#[\da-f]{6}$/i;
  const valid =
    stages.every(
      (s) =>
        Number.isInteger(s.dpi) &&
        s.dpi >= 100 &&
        s.dpi <= 19000 &&
        hex.test(s.color),
    ) &&
    Number.isInteger(debounce) &&
    debounce >= 0 &&
    debounce <= 32;
  const values = {
    Dpi: {
      stages: stages.map((s) => s.dpi),
      colors: stages.map((s) => hexRgb(s.color)),
      active: +stage,
    },
    Polling: +poll,
    Debounce: debounce,
    Sleep: +sleep,
  };
  // What differs from the profile's values, or from the starting fields if it has none.
  const [initial] = useState(values);
  const known = { ...initial, ...mouseValues(config) };
  const changes = Object.fromEntries(
    Object.entries(values).filter(([k, v]) => !same(v, known[k])),
  );
  const changed = Object.keys(changes).length > 0;
  const reset = () => {
    setStages(dpiDefaults);
    setStage("5");
    setPoll("1000");
    setDebounce(0);
    setSleep("5");
  };
  return (
    <Panel>
      <SectionTitle
        title="Performance"
        description="Saved in your profile. The mouse can't report its values, so these are the last ones you sent from here."
      />
      <Row
        name="DPI sensitivity"
        hint="How far the cursor moves when you move the mouse one inch."
        text="The DPI button on the mouse cycles through these stages. The mouse lights up in the stage's color when you switch."
      >
        <Stack gap="xs">
          {stages.map((s, i) => (
            <Group key={i} gap="xs" grow wrap="nowrap">
              <NumberInput
                aria-label={`Stage ${i + 1}`}
                leftSection={i + 1}
                min={100}
                max={19000}
                step={50}
                allowDecimal={false}
                value={s.dpi}
                onChange={(v) => edit(i, { dpi: v })}
              />
              <ColorInput
                aria-label={`Stage ${i + 1} color`}
                format="hex"
                value={s.color}
                onChange={(v) => edit(i, { color: v })}
                swatches={swatches}
                withEyeDropper={false}
              />
            </Group>
          ))}
          <Group gap="xs" grow>
            <Button
              variant="default"
              disabled={stages.length >= 6}
              onClick={() => setStages((s) => [...s, dpiDefaults[s.length]])}
            >
              Add stage
            </Button>
            <Button
              variant="default"
              disabled={stages.length <= 1}
              onClick={() => {
                setStages((s) => s.slice(0, -1));
                setStage((a) => String(Math.min(+a, stages.length - 1)));
              }}
            >
              Remove last
            </Button>
          </Group>
        </Stack>
      </Row>
      <Row
        name="Active stage"
        text="The stage the mouse switches to when you apply."
      >
        <Select
          aria-label="Active stage"
          value={stage}
          onChange={(v) => setStage(v || "1")}
          data={stages.map((_, i) => String(i + 1))}
        />
      </Row>
      <Row
        name="Polling rate"
        text="How many times per second the mouse reports to the PC. Lower rates use a little less battery."
      >
        <Select
          aria-label="Polling rate"
          data={["125", "250", "500", "1000"].map((v) => ({
            value: v,
            label: `${v} Hz`,
          }))}
          value={poll}
          onChange={(v) => setPoll(v || "1000")}
        />
      </Row>
      <Row
        name="Debounce (ms)"
        text="How long a button ignores extra contact after a click. Raise it if one click sometimes counts as two."
      >
        <NumberInput
          aria-label="Debounce (ms)"
          value={debounce}
          onChange={setDebounce}
          min={0}
          max={32}
          allowDecimal={false}
        />
      </Row>
      <Row
        name="Sleep when idle"
        text="The mouse goes to sleep after this long without use, lights included. Move it or click to wake it."
      >
        <Select
          aria-label="Sleep when idle"
          data={["1", "3", "5", "10", "15", "30"].map((v) => ({
            value: v,
            label: v === "1" ? "1 minute" : `${v} minutes`,
          }))}
          value={sleep}
          onChange={(v) => setSleep(v || "5")}
        />
      </Row>
      <Row
        text={
          changed
            ? "Only what you changed is sent, once you apply it."
            : "Use this if another app changed the mouse."
        }
      >
        <Button
          variant="default"
          flex="none"
          px="xs"
          aria-label="Reset mouse settings"
          onClick={reset}
        >
          Reset
        </Button>
        <Button
          variant={changed ? "filled" : "default"}
          px="xs"
          disabled={!valid}
          // The second click of a double-click would send everything.
          onClick={(e) =>
            e.detail < 2 && (changed ? write(changes) : write(values, true))
          }
        >
          {changed ? "Apply changes" : "Send all again"}
        </Button>
      </Row>
    </Panel>
  );
}
