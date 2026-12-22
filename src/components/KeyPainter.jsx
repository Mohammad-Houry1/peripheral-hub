import React, { useEffect, useState } from "react";
import { Button, ColorInput, Group } from "@mantine/core";
import { hinted } from "./hinted";
import Panel from "./Panel";
import SectionTitle from "./SectionTitle";
import { keyboardRows } from "../devices";
import { hexRgb, swatches } from "../lighting";
import css from "../App.module.css";

// Legends glow in the key's color; an unlit key gets a dim gray legend.
const legend = (hex) => {
  const [r, g, b] = hexRgb("#" + hex);
  return Math.max(r, g, b) < 40 ? "#4b534e" : "#" + hex;
};
const shifted = {
  "`": "~",
  1: "!",
  2: "@",
  3: "#",
  4: "$",
  5: "%",
  6: "^",
  7: "&",
  8: "*",
  9: "(",
  0: ")",
  "-": "_",
  "=": "+",
  "[": "{",
  "]": "}",
  "\\": "|",
  ";": ":",
  "'": '"',
  ",": "<",
  ".": ">",
  "/": "?",
};
export default function KeyPainter({ config, save }) {
  const [brush, setBrush] = useState("#FF595E");
  const valid = /^#[\da-f]{6}$/i.test(brush);
  // A stroke paints every key the pointer crosses and saves once on release.
  // Starting on a key that already has the brush color erases instead.
  const [stroke, setStroke] = useState(null);
  const keys = stroke?.keys || config.keys;
  const apply = (from, led, erase) => {
    const next = { ...from };
    if (erase) delete next[led];
    else next[led] = brush.slice(1).toUpperCase();
    return next;
  };
  const isBrush = (led) => config.keys[led] === brush.slice(1).toUpperCase();
  const start = (led) =>
    setStroke({
      erase: isBrush(led),
      keys: apply(config.keys, led, isBrush(led)),
    });
  const extend = (led) =>
    setStroke((s) => s && { ...s, keys: apply(s.keys, led, s.erase) });
  useEffect(() => {
    if (!stroke) return;
    const end = () => {
      setStroke(null);
      save({ ...config, keys: stroke.keys, keyboard_rgb: true }, "");
    };
    const cancel = () => setStroke(null);
    window.addEventListener("pointerup", end);
    window.addEventListener("pointercancel", cancel);
    return () => {
      window.removeEventListener("pointerup", end);
      window.removeEventListener("pointercancel", cancel);
    };
  }, [stroke, config, save]);
  const used = Object.entries(
    Object.values(keys).reduce((n, c) => ({ ...n, [c]: (n[c] || 0) + 1 }), {}),
  ).sort((a, b) => b[1] - a[1]);
  return (
    <Panel>
      <SectionTitle
        title="Key colors"
        description="Click a key to paint it, or hold and drag across several. Start on a key that already has this color to erase."
      />
      <Group align="end" mb="md">
        <ColorInput
          label={hinted("Paint color", "The color a click puts on a key.")}
          format="hex"
          value={brush}
          onChange={setBrush}
          swatches={swatches}
          flex={1}
        />
        <Button
          variant="default"
          disabled={!Object.keys(config.keys).length}
          onClick={() => save({ ...config, keys: {} }, "Key colors cleared")}
        >
          Clear key colors
        </Button>
      </Group>
      <div className={css.keyboard}>
        <div className={css.keyboardGrid}>
          {keyboardRows.map((row, r) => (
            <div key={r} className={css.keyRow}>
              {row.map((k, i) => {
                if (typeof k === "number")
                  return (
                    <span
                      key={`${r}-${i}`}
                      style={{ gridColumn: `span ${k * 4}` }}
                    />
                  );
                const [label, led, w = 1, name = label] = k;
                const color = keys[led] || config.color;
                return (
                  <button
                    key={led}
                    className={css.key}
                    style={{
                      gridColumn: `span ${w * 4}`,
                      "--key": "#" + color,
                      "--legend": legend(color),
                    }}
                    disabled={!valid}
                    aria-label={`${name}: #${color}`}
                    aria-pressed={!!keys[led]}
                    onPointerDown={(e) => {
                      if (e.button !== 0) return;
                      // Touch captures the pointer; release it so other keys see the drag.
                      if (e.currentTarget.hasPointerCapture(e.pointerId))
                        e.currentTarget.releasePointerCapture(e.pointerId);
                      start(led);
                    }}
                    onPointerEnter={() => extend(led)}
                    onClick={(e) => {
                      // Enter or Space: pointer clicks were handled above.
                      if (e.detail === 0)
                        save(
                          {
                            ...config,
                            keyboard_rgb: true,
                            keys: apply(config.keys, led, isBrush(led)),
                          },
                          "",
                        );
                    }}
                  >
                    {shifted[label] && (
                      <small className={css.keyShift}>{shifted[label]}</small>
                    )}
                    {label}
                  </button>
                );
              })}
            </div>
          ))}
        </div>
      </div>
      {used.length > 0 && (
        <div className={css.usedColors}>
          {used.map(([c, n]) => (
            <button
              key={c}
              aria-label={`Paint with #${c}, on ${n} keys`}
              aria-pressed={brush.toUpperCase() === "#" + c}
              onClick={() => setBrush("#" + c)}
            >
              <i style={{ background: "#" + c }} />#{c} <small>{n}</small>
            </button>
          ))}
        </div>
      )}
    </Panel>
  );
}
