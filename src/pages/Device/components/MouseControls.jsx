import React, { useState } from "react";
import { Button, ColorInput, Group, NumberInput, Select } from "@mantine/core";
import { hinted } from "../../../components/hinted";
import Panel from "../../../components/Panel";
import SectionTitle from "../../../components/SectionTitle";
import { hexRgb, rgbHex, swatches } from "../../../lighting";
import { lastSent, same } from "../../../sent";
import css from "../../../App.module.css";

// The DPI stages and colors Glorious CORE showed on the owner's mouse.
const dpiDefaults = [
  { dpi: 400, color: "#ffa40d" },
  { dpi: 600, color: "#ba01ff" },
  { dpi: 800, color: "#26b4ff" },
  { dpi: 1000, color: "#ff2626" },
  { dpi: 1100, color: "#2ef6ca" },
  { dpi: 3200, color: "#18b30a" },
];
export default function MouseControls({ write }) {
  const [sent] = useState(lastSent),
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
  // What differs from the last values sent, or from the starting fields if none were.
  const [initial] = useState(values);
  const known = { ...initial, ...lastSent() };
  const changes = Object.fromEntries(
    Object.entries(values).filter(([k, v]) => !same(v, known[k])),
  );
  const changed = Object.keys(changes).length > 0;
  return (
    <Panel>
      <SectionTitle
        title="Performance"
        description="The mouse can't report its current values. These fields start with the last ones you sent from here."
      />
      <div className={css.fieldBlock}>
        <strong>
          {hinted(
            "DPI sensitivity",
            "How far the cursor moves when you move the mouse one inch. The DPI button on the mouse cycles through these stages, and the mouse lights up in the stage's color when you switch.",
          )}
        </strong>
        <div className={css.fourFields}>
          {stages.map((s, i) => (
            <div key={i}>
              <NumberInput
                label={`Stage ${i + 1}`}
                min={100}
                max={19000}
                step={50}
                allowDecimal={false}
                value={s.dpi}
                onChange={(v) => edit(i, { dpi: v })}
              />
              <ColorInput
                size="xs"
                mt={6}
                aria-label={`Stage ${i + 1} color`}
                format="hex"
                value={s.color}
                onChange={(v) => edit(i, { color: v })}
                swatches={swatches}
              />
            </div>
          ))}
        </div>
        <Group gap="xs">
          <Button
            variant="subtle"
            size="xs"
            disabled={stages.length >= 6}
            onClick={() => setStages((s) => [...s, dpiDefaults[s.length]])}
          >
            Add stage
          </Button>
          <Button
            variant="subtle"
            size="xs"
            disabled={stages.length <= 1}
            onClick={() => {
              setStages((s) => s.slice(0, -1));
              setStage((a) => String(Math.min(+a, stages.length - 1)));
            }}
          >
            Remove last stage
          </Button>
        </Group>
        <Select
          label={hinted(
            "Active stage",
            "The stage the mouse switches to when you apply.",
          )}
          value={stage}
          onChange={(v) => setStage(v || "1")}
          data={stages.map((_, i) => String(i + 1))}
          w={130}
        />
      </div>
      <div className={css.fieldBlock}>
        <Select
          label={hinted(
            "Polling rate",
            "How many times per second the mouse reports to the PC. 1000 Hz feels smoothest. Lower rates use a little less battery.",
          )}
          data={["125", "250", "500", "1000"].map((v) => ({
            value: v,
            label: `${v} Hz`,
          }))}
          value={poll}
          onChange={(v) => setPoll(v || "1000")}
        />
        <NumberInput
          label={hinted(
            "Debounce (ms)",
            "How long a button ignores extra contact after a click. Raise it if one click sometimes counts as two.",
          )}
          value={debounce}
          onChange={setDebounce}
          min={0}
          max={32}
          allowDecimal={false}
        />
        <Select
          label={hinted(
            "Sleep when idle",
            "The mouse goes to sleep after this long without use, lights included. Move it or click to wake it.",
          )}
          data={["1", "3", "5", "10", "15", "30"].map((v) => ({
            value: v,
            label: v === "1" ? "1 minute" : `${v} minutes`,
          }))}
          value={sleep}
          onChange={(v) => setSleep(v || "5")}
        />
      </div>
      <div className={css.saveRow}>
        <Button
          variant={changed ? "filled" : "default"}
          disabled={!valid}
          // The second click of a double-click would send everything.
          onClick={(e) => e.detail < 2 && write(changed ? changes : values)}
        >
          {changed ? "Apply changes" : "Send all again"}
        </Button>
        <p className={css.note}>
          {changed
            ? "Only what you changed is sent."
            : "Use this if another app changed the mouse."}
        </p>
      </div>
    </Panel>
  );
}
