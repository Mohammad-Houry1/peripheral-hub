import React from "react";
import LookControls from "../../../components/LookControls";
import Panel from "../../../components/Panel";
import SectionTitle from "../../../components/SectionTitle";
import SwitchRow from "../../../components/SwitchRow";
import { playable, sharedLook, zoneEffects } from "../../../lighting";

export default function ZoneEditor({
  name,
  config,
  zone,
  effects = zoneEffects,
  onSave,
}) {
  // A synced zone shows the shared look, as far as it can play it.
  const look = { ...zone, ...(zone.sync && sharedLook(config)) };
  look.effect = playable(look.effect, effects);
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
        effects={effects}
        onChange={(part) => onSave({ ...look, ...part, sync: false })}
      />
    </Panel>
  );
}
