import React, { useEffect, useRef, useState } from "react";
import { ColorInput, ColorPicker, Select, Stack } from "@mantine/core";
import { effect, kbEffectGroups, swatches } from "../lighting";
import Row from "./Row";
import SliderRow from "./SliderRow";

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
    onChange: (v) => {
      raw.current = v;
      preview({ color: v.replace("#", "") });
    },
    // Typing "#ff0000" passes through the valid "#ff0", so wait for all six digits.
    onChangeEnd: () =>
      /^#[\da-f]{6}$/i.test(raw.current) &&
      apply({ color: raw.current.slice(1).toUpperCase() }),
  };
  const slider = (key, name) => (
    <SliderRow
      name={name}
      value={draft[key]}
      onChange={(v) => preview({ [key]: v })}
      onChangeEnd={(v) => apply({ [key]: v })}
    />
  );
  const off = draft.effect === "off";
  return (
    <>
      <Row
        name="Effect"
        text={effects === kbEffectGroups && effect(draft.effect).hint}
      >
        <Select
          aria-label="Effect"
          data={effects}
          value={draft.effect}
          allowDeselect={false}
          onChange={(v) => apply({ effect: v })}
        />
      </Row>
      {!off && effect(draft.effect).color && (
        <Row name={colorLabel}>
          <Stack gap={0}>
            <ColorInput {...color} aria-label={colorLabel} />
            <ColorPicker
              {...color}
              swatches={swatches}
              withPicker={false}
              swatchesPerRow={10}
              fullWidth
            />
          </Stack>
        </Row>
      )}
      {!off &&
        !["static", "perkey"].includes(draft.effect) &&
        slider("speed", "Speed")}
      {!off && slider("brightness", "Brightness")}
    </>
  );
}
