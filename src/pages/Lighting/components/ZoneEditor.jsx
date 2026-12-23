import React from "react";
import LookControls from "../../../components/LookControls";
import Panel from "../../../components/Panel";
import SectionTitle from "../../../components/SectionTitle";
import SwitchRow from "../../../components/SwitchRow";
import { sharedLook, zoneEffects } from "../../../lighting";

export default function ZoneEditor({ name, config, zone, onSave }) {
  const common = sharedLook(config);
  // A synced zone shows the shared look; an effect it can't play starts from Static.
  const look = !zone.sync
    ? zone
    : {
        ...common,
        effect: zoneEffects.some((e) => e.value === common.effect)
          ? common.effect
          : "static",
      };
  return (
    <Panel>
      <SectionTitle title={name} />
      <SwitchRow
        name="Sync with keyboard"
        aria-label={`Sync ${name} with keyboard`}
        text={
          zone.sync
            ? "Change anything below to give this zone its own look."
            : "This zone has its own look."
        }
        checked={zone.sync}
        onChange={(sync) => onSave({ sync })}
      />
      <LookControls
        look={look}
        source={config}
        effects={zoneEffects}
        onChange={(part) => onSave({ ...look, ...part, sync: false })}
      />
    </Panel>
  );
}
