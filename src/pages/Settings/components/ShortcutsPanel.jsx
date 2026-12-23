import React, { useState } from "react";
import { ActionIcon, Button } from "@mantine/core";
import { X } from "lucide-react";
import Panel from "../../../components/Panel";
import Row from "../../../components/Row";
import SectionTitle from "../../../components/SectionTitle";

const actions = {
  lights: "All lights on or off",
  next: "Next profile",
  previous: "Previous profile",
};
// "KeyL" is L, "Digit1" is 1, "ArrowRight" is Arrow Right.
const keyName = (code) =>
  code.replace(/^(Key|Digit)/, "").replace(/([a-z])([A-Z\d])/g, "$1 $2");

export default function ShortcutsPanel({ config, save }) {
  const [recording, setRecording] = useState(null);
  const [problem, setProblem] = useState("");
  const { shortcuts } = config;
  const stop = () => {
    setRecording(null);
    setProblem("");
  };
  const record = (action, e) => {
    if (recording !== action) return;
    // Tab still leaves the button.
    if (e.key === "Tab" && !e.ctrlKey && !e.altKey) return;
    e.preventDefault();
    if (e.key === "Escape") return stop();
    if (["Control", "Alt", "Shift", "Meta", "AltGraph"].includes(e.key)) return;
    if (e.metaKey || !(e.ctrlKey || e.altKey))
      return setProblem("Include Ctrl or Alt");
    // Windows' numbers: 1 Alt, 2 Ctrl, 4 Shift, and the browser's keyCode is its virtual-key code.
    const mods = +e.altKey + 2 * e.ctrlKey + 4 * e.shiftKey;
    const key = e.keyCode;
    const taken = Object.keys(actions).find(
      (a) =>
        a !== action &&
        shortcuts[a]?.mods === mods &&
        shortcuts[a]?.key === key,
    );
    if (taken) return setProblem(`Already used for ${actions[taken]}`);
    const label = [
      e.ctrlKey && "Ctrl",
      e.altKey && "Alt",
      e.shiftKey && "Shift",
      keyName(e.code),
    ]
      .filter(Boolean)
      .join(" + ");
    stop();
    save(
      {
        ...config,
        shortcuts: { ...shortcuts, [action]: { mods, key, label } },
      },
      "Shortcut saved",
    );
  };
  return (
    <Panel>
      <SectionTitle
        title="Keyboard shortcuts"
        description="They work in any program while the app runs, also from the tray."
      />
      {Object.entries(actions).map(([action, name]) => {
        const text =
          recording === action
            ? "Press the keys…"
            : (shortcuts[action]?.label ?? "Set keys");
        return (
          <Row
            key={action}
            name={name}
            text={recording === action && <span role="status">{problem}</span>}
          >
            <Button
              variant={recording === action ? "filled" : "default"}
              aria-label={`${name}: ${text}`}
              onClick={() => {
                setProblem("");
                setRecording(action);
              }}
              onKeyDown={(e) => record(action, e)}
              onBlur={stop}
            >
              {text}
            </Button>
            {shortcuts[action] && (
              <ActionIcon
                aria-label={`Remove keys for ${name}`}
                onClick={() => {
                  const { [action]: _, ...rest } = shortcuts;
                  save({ ...config, shortcuts: rest }, "Shortcut removed");
                }}
              >
                <X size={16} />
              </ActionIcon>
            )}
          </Row>
        );
      })}
    </Panel>
  );
}
