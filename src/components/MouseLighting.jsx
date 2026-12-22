import React, { useState } from "react";
import {
  ActionIcon,
  Alert,
  Button,
  ColorInput,
  Group,
  Select,
  Slider,
  Switch,
} from "@mantine/core";
import { CircleAlert, Plus, Trash2 } from "lucide-react";
import { hinted } from "./hinted";
import Panel from "./Panel";
import SectionTitle from "./SectionTitle";
import { hexRgb, mouseEffects, rgbHex, swatches } from "../lighting";
import { lastSent } from "../sent";
import css from "../App.module.css";

export default function MouseLighting({ write, config, save }) {
  const synced = config.sync_mouse;
  const [sent] = useState(() => lastSent().Lighting),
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
  return (
    <Panel>
      <SectionTitle
        title="Mouse lighting"
        description="Saved on the mouse when you apply, so it stays after a restart."
      />
      <div className={css.settingRow}>
        <div>
          <strong>
            {hinted(
              "Sync with keyboard",
              "Each keyboard change goes to the mouse as its closest built-in effect. Static, Per-key and the key-press effects become Solid in the main color (painted keys aren't copied). Breathing, Spectrum cycle and Rainbow wave use the mouse's own versions; Sun and Twilight fade between their two colors, Confetti becomes Spectrum cycle, Swipe becomes Tail and Flame becomes Rave. The mouse runs effects on its own timer, so animations won't stay in step. Every change is a write to the mouse's memory.",
            )}
          </strong>
          <p>The mouse follows the keyboard's effect and color.</p>
        </div>
        <Switch
          aria-label="Sync with keyboard"
          checked={synced}
          onChange={(e) =>
            save(
              { ...config, sync_mouse: e.currentTarget.checked },
              e.currentTarget.checked ? "Mouse synced" : "Mouse sync off",
            )
          }
        />
      </div>
      {synced ? (
        <Alert color="gray" icon={<CircleAlert size={18} />}>
          Synced with the keyboard. Turn sync off to set the mouse on its own.
        </Alert>
      ) : (
        <>
          <Select
            label={hinted(
              "Effect",
              "Solid: one color. Breathing: one color fading in and out. Breathing, several colors: fades between 2 to 7 colors. Spectrum cycle: fades through every color. Rainbow wave, Wave, Tail and Rave: moving patterns. Off saves the most battery.",
            )}
            data={mouseEffects}
            value={effect}
            onChange={(v) => pickEffect(v)}
          />
          {colors.map((c, i) => (
            <Group key={i} mt="md" align="end">
              <ColorInput
                label={max > 1 ? `Color ${i + 1}` : "Color"}
                value={c}
                onChange={(v) =>
                  setColors((x) => x.map((y, j) => (j === i ? v : y)))
                }
                format="hex"
                swatches={swatches}
                flex={1}
              />
              {colors.length > min && (
                <ActionIcon
                  variant="subtle"
                  color="red"
                  size="lg"
                  mb={4}
                  aria-label={`Remove color ${i + 1}`}
                  onClick={() => setColors((x) => x.filter((_, j) => j !== i))}
                >
                  <Trash2 size={16} />
                </ActionIcon>
              )}
            </Group>
          ))}
          {colors.length < max && (
            <Button
              mt="sm"
              variant="subtle"
              leftSection={<Plus size={15} />}
              onClick={() =>
                setColors((x) => [...x, swatches[x.length % swatches.length]])
              }
            >
              Add color
            </Button>
          )}
          {fx.speed && (
            <>
              <div className={css.sliderLabel}>
                <b>{hinted("Speed", "How fast the effect moves.")}</b>
                <span>{rate}%</span>
              </div>
              <Slider
                min={0}
                max={100}
                thumbLabel="Speed"
                value={rate}
                onChange={setRate}
                color="lime"
              />
            </>
          )}
          {effect !== "0" && (
            <>
              <div className={css.sliderLabel}>
                <b>
                  {hinted(
                    split ? "Cable brightness" : "Brightness",
                    split
                      ? "Brightness while the mouse is plugged in."
                      : "Used both on the cable and on wireless. Lower brightness lasts longer on battery.",
                  )}
                </b>
                <span>{brightness}%</span>
              </div>
              <Slider
                min={0}
                max={100}
                thumbLabel={split ? "Cable brightness" : "Brightness"}
                value={brightness}
                onChange={setBrightness}
                color="lime"
              />
              <Switch
                mt="md"
                label="Separate wireless brightness"
                checked={split}
                onChange={(e) => setSplit(e.currentTarget.checked)}
              />
              {split && (
                <>
                  <div className={css.sliderLabel}>
                    <b>
                      {hinted(
                        "Wireless brightness",
                        "Brightness on battery. Lower lasts longer.",
                      )}
                    </b>
                    <span>{air}%</span>
                  </div>
                  <Slider
                    min={0}
                    max={100}
                    thumbLabel="Wireless brightness"
                    value={air}
                    onChange={setAir}
                    color="lime"
                  />
                </>
              )}
            </>
          )}
          <Button
            mt="xl"
            disabled={!valid}
            onClick={() =>
              write({
                Lighting: {
                  effect: +effect,
                  colors: colors.map(hexRgb),
                  rate,
                  brightness,
                  wireless: split ? air : null,
                },
              })
            }
          >
            Apply mouse lighting
          </Button>
        </>
      )}
    </Panel>
  );
}
