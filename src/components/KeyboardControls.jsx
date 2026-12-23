import React from "react";
import LookControls from "./LookControls";
import OnboardSave from "./OnboardSave";
import Panel from "./Panel";
import SectionTitle from "./SectionTitle";
import SwitchRow from "./SwitchRow";
import { kbEffectGroups, sharedLook, withShared } from "../lighting";

export default function KeyboardControls({
  config,
  save,
  unsaved,
  saveToKeyboard,
}) {
  // Changing the lighting here also turns live control on, so the keys show it.
  const change = (part) =>
    save({ ...withShared(config, part), keyboard_rgb: true });
  return (
    <>
      <Panel>
        <SectionTitle
          title="Keyboard lighting"
          description="Shows on the keyboard once you apply it. Save it to the keyboard to keep it when the app is closed."
        />
        <LookControls
          look={sharedLook(config)}
          source={config}
          effects={kbEffectGroups}
          colorLabel={config.kb_effect === "perkey" ? "Base color" : "Color"}
          onChange={change}
        />
        <SwitchRow
          name="Live control"
          hint="While the app runs, it sends your lighting to the keyboard about 20 times a second. With this off, the keyboard shows its saved profile."
          text="Close NGENUITY first."
          checked={config.keyboard_rgb}
          onChange={(on) => save({ ...config, keyboard_rgb: on })}
        />
        <SwitchRow
          name="LEDs on"
          text="This profile's keys and every synced part. Off keeps them dark."
          checked={config.rgb_enabled}
          onChange={(on) => save({ ...config, rgb_enabled: on })}
        />
      </Panel>
      <OnboardSave
        config={config}
        unsaved={unsaved}
        saveToKeyboard={saveToKeyboard}
      />
    </>
  );
}
