import React, { useEffect, useState } from "react";
import { Select } from "@mantine/core";
import ApplyRow from "../../../components/ApplyRow";
import Panel from "../../../components/Panel";
import Row from "../../../components/Row";
import SectionTitle from "../../../components/SectionTitle";
import { same } from "../../../sent";
import css from "./Equalizer.module.css";

// In half decibels, for headsets with ten bands.
const curves = {
  Bass: [7, 11, 8, 2, -3, -3, -2, -2, -2, -2],
  Focus: [-10, -7, -2, -7, -5, 8, 12, -7, 0, 0],
  Smiley: [6, 7, 3, -3, -8, -8, -5, 3, 6, 8],
};
const hertz = (hz) => (hz < 1000 ? `${hz}` : `${+(hz / 1000).toFixed(1)}k`);
const decibels = (half) => `${half > 0 ? "+" : ""}${half / 2}`;

export default function Equalizer({ control: c, answers, disabled, onSet }) {
  const flat = c.bands.map(() => 0);
  const presets = {
    Flat: flat,
    ...(c.bands.length === 10 && c.options[1] - c.options[0] === 1 && curves),
  };
  const [draft, setDraft] = useState(null);
  useEffect(() => setDraft(null), [answers]);
  const gains = draft ?? (c.value.length ? c.value : flat);
  const preset = Object.keys(presets).find((p) => same(presets[p], gains));
  return (
    <Panel>
      <SectionTitle title="Equalizer" description={c.note} />
      <Row name="Preset" text="Or move the bands below.">
        <Select
          aria-label="Equalizer preset"
          data={[...Object.keys(presets), ...(preset ? [] : ["Custom"])]}
          placeholder="Not set yet"
          value={draft || c.value.length ? (preset ?? "Custom") : null}
          allowDeselect={false}
          disabled={disabled}
          onChange={(p) => presets[p] && setDraft(presets[p])}
        />
      </Row>
      <div className={css.bands}>
        {c.bands.map((hz, i) => (
          <label key={hz}>
            <span>{decibels(gains[i])}</span>
            <input
              type="range"
              aria-label={`${hz} Hz`}
              aria-valuetext={decibels(gains[i])}
              min={c.options[0]}
              max={c.options.at(-1)}
              step={c.options[1] - c.options[0]}
              value={gains[i]}
              disabled={disabled}
              onChange={(e) => setDraft(gains.with(i, +e.target.value))}
            />
            <span>{hertz(hz)}</span>
          </label>
        ))}
      </div>
      <ApplyRow
        what="equalizer"
        disabled={!draft || same(draft, c.value)}
        locked={disabled}
        onApply={() => onSet([[c.id, gains]])}
        onReset={() => setDraft(flat)}
      />
    </Panel>
  );
}
