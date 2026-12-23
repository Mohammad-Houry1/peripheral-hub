import React, { useEffect, useState } from "react";
import { Select, Slider } from "@mantine/core";
import Panel from "../../../components/Panel";
import Row from "../../../components/Row";
import row from "../../../components/Row.module.css";
import SectionTitle from "../../../components/SectionTitle";
import SwitchRow from "../../../components/SwitchRow";
import Equalizer from "./Equalizer";

// Every setting a headset can have; see Setting in audio.rs. Each page shows only its own.
const settings = {
  noise: {
    name: "Noise cancelling",
    text: "Transparency lets you hear what's around you.",
    labels: ["Off", "Transparency", "On"],
  },
  noise_level: { name: "Noise cancelling strength" },
  transparency: {
    name: "Transparency level",
    text: "How much you hear of what's around you.",
  },
  preset: { name: "Sound" },
  sidetone: {
    name: "Hear your own voice",
    text: "Plays your microphone in the headset (sidetone).",
  },
  mic: { name: "Microphone volume" },
  mic_noise: { name: "Microphone noise reduction" },
  mute_light: {
    name: "Mute light",
    text: "How bright the light is that shows a muted microphone.",
  },
  limiter: { name: "Volume limiter", text: "Keeps loud sounds down." },
  voice: { name: "Voice prompts" },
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
  },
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
function Setting({ control, answers, disabled, onSet }) {
  const { id } = control;
  const { name, text } = settings[id];
  // Shows a change until the headset's answer is in.
  const [draft, setDraft] = useState(null);
  useEffect(() => setDraft(null), [answers]);
  const value = draft ?? control.value[0];
  const known = value !== undefined;
  const set = (v) => {
    setDraft(v);
    onSet(id, [v]);
  };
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
        onChange={(on) => set(+on)}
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
          onChange={(v) => set(+v)}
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
        onChange={(i) => setDraft(options[i])}
        onChangeEnd={(i) => set(options[i])}
      />
      <span className={row.value}>{known ? `${percent}%` : "–"}</span>
    </Row>
  );
}
export default function HeadsetSettings({ reading: r, answers, onSet }) {
  const disabled = !r.present || !!r.paused;
  const own = { answers, disabled, onSet };
  const equalizer = r.controls.find((c) => c.id === "eq");
  const others = r.controls.filter((c) => settings[c.id]);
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
            <Setting key={c.id} control={c} {...own} />
          ))}
        </Panel>
      )}
      {equalizer && <Equalizer control={equalizer} {...own} />}
    </>
  );
}
