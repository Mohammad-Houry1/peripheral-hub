import React from "react";
import { Switch } from "@mantine/core";
import { hinted } from "./hinted";
import LookControls from "./LookControls";
import Panel from "./Panel";
import SectionTitle from "./SectionTitle";
import { kbEffectGroups, sharedLook, withShared } from "../lighting";
import OnboardSave from "./OnboardSave";
import css from "../App.module.css";

export default function KeyboardControls({ config, save, saveToKeyboard }) {
  // Changing the lighting here also turns live control on, so the keys show it.
  const change = (part) =>
    save({ ...withShared(config, part), keyboard_rgb: true }, "");
  return (
    <Panel>
      <SectionTitle
        title="Keyboard lighting"
        description="Changes show on the keyboard right away. Save them to the keyboard to keep them when the app is closed."
      />
      <LookControls
        look={sharedLook(config)}
        source={config}
        effects={kbEffectGroups}
        colorLabel={config.kb_effect === "perkey" ? "Base color" : "Color"}
        onChange={change}
      />
      <div className={css.settingRow}>
        <div>
          <strong>
            {hinted(
              "Live control",
              "While the app runs, it sends your lighting to the keyboard about 20 times a second. With this off, the keyboard shows its saved profile.",
            )}
          </strong>
          <p>Close NGENUITY or OpenRGB first.</p>
        </div>
        <Switch
          aria-label="Live control"
          checked={config.keyboard_rgb}
          onChange={(e) =>
            save({ ...config, keyboard_rgb: e.currentTarget.checked }, "")
          }
        />
      </div>
      <div className={css.settingRow}>
        <div>
          <strong>LEDs on</strong>
          <p>Turn off to blank the keys and every synced part.</p>
        </div>
        <Switch
          aria-label="LEDs on"
          checked={config.rgb_enabled}
          onChange={(e) =>
            save({ ...config, rgb_enabled: e.currentTarget.checked }, "")
          }
        />
      </div>
      <OnboardSave config={config} saveToKeyboard={saveToKeyboard} />
    </Panel>
  );
}
