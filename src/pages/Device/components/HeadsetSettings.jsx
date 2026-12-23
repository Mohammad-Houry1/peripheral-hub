import React, { useEffect, useState } from "react";
import { Select, Slider } from "@mantine/core";
import ApplyRow from "../../../components/ApplyRow";
import Panel from "../../../components/Panel";
import Row from "../../../components/Row";
import row from "../../../components/Row.module.css";
import SectionTitle from "../../../components/SectionTitle";
import SwitchRow from "../../../components/SwitchRow";
import Equalizer from "./Equalizer";

// Every setting a headset can have; see Setting in audio.rs. Each page shows only its own.
// `start` is what Reset picks, or the closest a headset has: its first step without one. Makers don't
// say what theirs are, so these turn extras off and volumes up.
const most = 999;
const settings = {
  noise: {
    name: "Noise cancelling",
    text: "Transparency lets you hear what's around you.",
    labels: ["Off", "Transparency", "On"],
  },
  noise_level: { name: "Noise cancelling strength", start: most },
  transparency: {
    name: "Transparency level",
    text: "How much you hear of what's around you.",
    start: most,
  },
  preset: { name: "Sound" },
  sidetone: {
    name: "Hear your own voice",
    text: "Plays your microphone in the headset (sidetone).",
  },
  mic: { name: "Microphone volume", start: most },
  mic_noise: { name: "Microphone noise reduction" },
  mute_light: {
    name: "Mute light",
    text: "How bright the light is that shows a muted microphone.",
    start: most,
  },
  limiter: { name: "Volume limiter", text: "Keeps loud sounds down." },
  voice: { name: "Voice prompts", start: 1 },
  bluetooth: {
    name: "Start with Bluetooth on",
    text: "Turns Bluetooth on together with the headset.",
  },
  calls: {
    name: "During a Bluetooth call",
    labels: ["Keep game sound", "Lower game sound", "Mute game sound"],
  },
  dnd: {
    name: "Do not disturb",
    text: "Keeps calls on your phone from interrupting the sound of your PC.",
  },
  off: {
    name: "Turn off when idle",
    text: "Press the headset's power button to turn it back on.",
    start: 15,
  },
};
const start = ({ id, options }) => {
  const wanted = settings[id].start ?? options[0];
  const off = (v) => Math.abs(v - wanted);
  return options.reduce((best, v) => (off(v) < off(best) ? v : best));
};
const idle = (m) =>
  m === 0 ? "Never" : `${m} ${m === 1 ? "minute" : "minutes"}`;
// What each step is called, for settings with few of them.
const names = ({ id, names: own }, options) => {
  if (id === "off") return options.map(idle);
  if (own?.length) return own;
  if (id === "preset") return options.map((n) => `Preset ${n}`);
  if (settings[id].labels) return settings[id].labels;
  const levels = ["Off", "Low", "Medium", "High"];
  const few = options.at(-1) === 3 && options[0] <= 1;
  return few ? levels.slice(options[0]) : null;
};
function Setting({ control, value, disabled, onChange }) {
  const { id } = control;
  const { name } = settings[id];
  const text = [settings[id].text, control.note].filter(Boolean).join(" ");
  const known = value !== undefined;
  // The maker's app can set other times.
  const options =
    id === "off" && known && !control.options.includes(value)
      ? [...control.options, value].sort((a, b) => a - b)
      : control.options;
  const about = { name, text };
  if (options.length === 2)
    return (
      <SwitchRow
        name={name}
        text={[!known && "Not set yet.", text].filter(Boolean).join(" ")}
        checked={value === 1}
        disabled={disabled}
        onChange={(on) => onChange(+on)}
      />
    );
  const labels = names(control, options);
  if (labels)
    return (
      <Row {...about}>
        <Select
          aria-label={name}
          placeholder="Not set yet"
          data={options.map((v, i) => ({ value: `${v}`, label: labels[i] }))}
          value={known ? `${value}` : null}
          allowDeselect={false}
          disabled={disabled}
          onChange={(v) => onChange(+v)}
        />
      </Row>
    );
  const step = Math.max(0, options.indexOf(value));
  const percent = Math.round((step / (options.length - 1)) * 100);
  return (
    <Row {...about}>
      <Slider
        label={null}
        thumbLabel={name}
        max={options.length - 1}
        value={step}
        disabled={disabled}
        onChange={(i) => onChange(options[i])}
      />
      <span className={row.value}>{known ? `${percent}%` : "–"}</span>
    </Row>
  );
}
export default function HeadsetSettings({ reading: r, answers, onSet }) {
  const disabled = !r.present || !!r.paused;
  // What was picked, by setting. It shows until the headset's answers are in.
  const [draft, setDraft] = useState({});
  useEffect(() => setDraft({}), [answers]);
  const equalizer = r.controls.find((c) => c.id === "eq");
  const others = r.controls.filter((c) => settings[c.id]);
  const changes = others
    .filter((c) => c.id in draft && draft[c.id] !== c.value[0])
    .map((c) => [c.id, [draft[c.id]]]);
  return (
    <>
      {others.length > 0 && (
        <Panel>
          <SectionTitle
            title="Headset settings"
            description={
              r.paused
                ? `Close ${r.paused} to change these.`
                : "The headset keeps them. Settings it can't report are shown as you last set them here."
            }
          />
          {others.map((c) => (
            <Setting
              key={c.id}
              control={c}
              value={draft[c.id] ?? c.value[0]}
              disabled={disabled}
              onChange={(v) => setDraft((d) => ({ ...d, [c.id]: v }))}
            />
          ))}
          <ApplyRow
            what="headset settings"
            disabled={!changes.length}
            locked={disabled}
            onApply={() => onSet(changes)}
            onReset={() =>
              setDraft(Object.fromEntries(others.map((c) => [c.id, start(c)])))
            }
          />
        </Panel>
      )}
      {equalizer && (
        <Equalizer
          control={equalizer}
          answers={answers}
          disabled={disabled}
          onSet={onSet}
        />
      )}
    </>
  );
}
