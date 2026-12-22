import React from "react";
import LookControls from "../../../components/LookControls";
import { sharedLook, zoneEffects } from "../../../lighting";
import SyncRow from "./SyncRow";
import css from "../../../App.module.css";

export default function ZoneEditor({ name, config, zone, onSave }) {
  const shared = sharedLook(config);
  // A synced zone shows the shared look; an effect it can't play starts from Static.
  const look = !zone.sync
    ? zone
    : {
        ...shared,
        effect: zoneEffects.some((e) => e.value === shared.effect)
          ? shared.effect
          : "static",
      };
  return (
    <div className={css.subsection}>
      <h3>{name}</h3>
      <SyncRow
        name="Sync with keyboard"
        aria-label={`Sync ${name} with keyboard`}
        text={
          zone.sync
            ? "Change anything below to give this zone its own look."
            : "This zone has its own look."
        }
        checked={zone.sync}
        onChange={(e) => onSave({ sync: e.currentTarget.checked })}
      />
      <LookControls
        look={look}
        source={config}
        effects={zoneEffects}
        onChange={(part) => onSave({ ...look, ...part, sync: false })}
      />
    </div>
  );
}
