import React, { useEffect, useRef, useState } from "react";
import { ColorInput, ColorPicker, Select, Slider } from "@mantine/core";
import { effect, kbEffectGroups, swatches } from "../lighting";
import css from "../App.module.css";

// Applies each change at once; sliders and color drags apply on release.
// `source` is the config the look comes from: a new one resets the controls.
export default function LookControls({
  look,
  source,
  effects,
  colorLabel = "Color",
  onChange,
}) {
  const [draft, setDraft] = useState(look);
  const raw = useRef("");
  useEffect(() => setDraft(look), [source]);
  const preview = (part) => setDraft((d) => ({ ...d, ...part }));
  const apply = (part) => {
    preview(part);
    onChange(part);
  };
  const color = {
    format: "hex",
    value: "#" + draft.color,
    swatches,
    onChange: (v) => {
      raw.current = v;
      preview({ color: v.replace("#", "") });
    },
    // Typing "#ff0000" passes through the valid "#ff0", so wait for all six digits.
    onChangeEnd: () =>
      /^#[\da-f]{6}$/i.test(raw.current) &&
      apply({ color: raw.current.slice(1).toUpperCase() }),
  };
  const slider = (key, label) => (
    <>
      <div className={css.sliderLabel}>
        <b>{label}</b>
        <span>{draft[key]}%</span>
      </div>
      <Slider
        value={draft[key]}
        onChange={(v) => preview({ [key]: v })}
        onChangeEnd={(v) => apply({ [key]: v })}
        color="lime"
        thumbLabel={label}
      />
    </>
  );
  const off = draft.effect === "off";
  return (
    <>
      {!off && effect(draft.effect).color && (
        <div className={css.colorRow}>
          <ColorInput {...color} label={colorLabel} />
          <ColorPicker {...color} withPicker={false} swatchesPerRow={10} />
        </div>
      )}
      <Select
        mt="md"
        label="Effect"
        description={
          effects === kbEffectGroups ? effect(draft.effect).hint : undefined
        }
        data={effects}
        value={draft.effect}
        allowDeselect={false}
        onChange={(v) => apply({ effect: v })}
      />
      {!off &&
        !["static", "perkey"].includes(draft.effect) &&
        slider("speed", "Speed")}
      {!off && slider("brightness", "Brightness")}
    </>
  );
}
