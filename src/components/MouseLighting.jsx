import React, { useState } from "react";
import { ActionIcon, Button, ColorInput, Select } from "@mantine/core";
import { Plus, Trash2 } from "lucide-react";
import ApplyRow from "./ApplyRow";
import Panel from "./Panel";
import Row from "./Row";
import SectionTitle from "./SectionTitle";
import SliderRow from "./SliderRow";
import SwitchRow from "./SwitchRow";
import { hexRgb, mouseEffects, rgbHex, swatches } from "../lighting";
import { mouseValues } from "../sent";

export default function MouseLighting({ write, config, save }) {
  const [synced, setSynced] = useState(config.sync_mouse),
    [sent] = useState(() => mouseValues(config).Lighting),
    [effect, setEffect] = useState(String(sent?.effect ?? 4)),
    [colors, setColors] = useState(sent?.colors.map(rgbHex) ?? ["#B9F77F"]),
    [rate, setRate] = useState(sent?.rate ?? 50),
    [brightness, setBrightness] = useState(sent?.brightness ?? 100),
    [split, setSplit] = useState(sent?.wireless != null),
    [air, setAir] = useState(sent?.wireless ?? 100);
  const fx = mouseEffects.find((e) => e.value === effect);
  const [min, max] = fx.colors;
  const pickEffect = (v) => {
    const next = mouseEffects.find((e) => e.value === v) || mouseEffects[0];
    setEffect(next.value);
    setColors((c) => {
      const kept = c.slice(0, next.colors[1]);
      while (kept.length < next.colors[0])
        kept.push(swatches[kept.length % swatches.length]);
      return kept;
    });
  };
  const valid = colors.every((c) => /^#[\da-f]{6}$/i.test(c));
  const turned = synced !== config.sync_mouse;
  // With the lights off, only following the keyboard can change.
  const writes = !synced && !config.lights_off;
  const apply = () => {
    if (turned)
      save({ ...config, sync_mouse: synced }, synced ? "Mouse synced" : "");
    if (writes)
      write({
        Lighting: {
          effect: +effect,
          colors: colors.map(hexRgb),
          rate,
          brightness,
          wireless: split ? air : null,
        },
      });
  };
  const reset = () => {
    setSynced(false);
    setEffect("4");
    setColors(["#B9F77F"]);
    setRate(50);
    setBrightness(100);
    setSplit(false);
    setAir(100);
  };
  return (
    <Panel>
      <SectionTitle title="Mouse lighting" />
      <SwitchRow
        name="Sync with keyboard"
        hint="Each keyboard change goes to the mouse as its closest built-in effect. Static, Per-key and the key-press effects become Solid in the main color (painted keys aren't copied). Breathing, Spectrum cycle and Rainbow wave use the mouse's own versions; Sun and Twilight fade between their two colors, Confetti becomes Spectrum cycle, Swipe becomes Tail and Flame becomes Rave. The mouse runs effects on its own timer, so animations won't stay in step. Every change is a write to the mouse's memory."
        text={
          synced
            ? "The mouse follows the keyboard's effect and color. Turn this off to set it on its own."
            : "The mouse follows the keyboard's effect and color."
        }
        checked={synced}
        onChange={setSynced}
      />
      {!synced && (
        <>
          <Row
            name="Effect"
            hint="Solid: one color. Breathing: one color fading in and out. Breathing, several colors: fades between 2 to 7 colors. Spectrum cycle: fades through every color. Rainbow wave, Wave, Tail and Rave: moving patterns. Off saves the most battery."
          >
            <Select
              aria-label="Effect"
              data={mouseEffects}
              value={effect}
              onChange={(v) => pickEffect(v)}
            />
          </Row>
          {colors.map((c, i) => {
            const label = max > 1 ? `Color ${i + 1}` : "Color";
            return (
              <Row key={i} name={label}>
                <ColorInput
                  aria-label={label}
                  value={c}
                  onChange={(v) =>
                    setColors((x) => x.map((y, j) => (j === i ? v : y)))
                  }
                  format="hex"
                  swatches={swatches}
                />
                {colors.length > min && (
                  <ActionIcon
                    aria-label={`Remove color ${i + 1}`}
                    onClick={() =>
                      setColors((x) => x.filter((_, j) => j !== i))
                    }
                  >
                    <Trash2 size={16} />
                  </ActionIcon>
                )}
              </Row>
            );
          })}
          {colors.length < max && (
            <Row text={`This effect takes up to ${max} colors.`}>
              <Button
                variant="default"
                leftSection={<Plus size={16} />}
                onClick={() =>
                  setColors((x) => [...x, swatches[x.length % swatches.length]])
                }
              >
                Add color
              </Button>
            </Row>
          )}
          {fx.speed && (
            <SliderRow name="Speed" value={rate} onChange={setRate} />
          )}
          {effect !== "0" && (
            <>
              <SliderRow
                name={split ? "Cable brightness" : "Brightness"}
                hint={
                  split
                    ? "Brightness while the mouse is plugged in."
                    : "Used both on the cable and on wireless. Lower brightness lasts longer on battery."
                }
                value={brightness}
                onChange={setBrightness}
              />
              <SwitchRow
                name="Separate wireless brightness"
                checked={split}
                onChange={setSplit}
              />
              {split && (
                <SliderRow
                  name="Wireless brightness"
                  hint="Brightness on battery. Lower lasts longer."
                  value={air}
                  onChange={setAir}
                />
              )}
            </>
          )}
        </>
      )}
      <ApplyRow
        what="mouse lighting"
        text="Saved on the mouse and in your profile when you apply it. Reset fills in the defaults."
        disabled={!(turned || writes) || (writes && !valid)}
        onApply={apply}
        onReset={reset}
      />
    </Panel>
  );
}
