import React from "react";
import ApplyRow from "./ApplyRow";
import Panel from "./Panel";
import css from "./LightBar.module.css";

// `light` comes from useDraft. `reset` is the settings with this page's lights at their defaults.
export default function LightBar({ light, reset }) {
  if (!reset && !light.changed) return null;
  return (
    <Panel className={css.bar}>
      <ApplyRow
        what="lighting"
        text={light.changed ? "Not applied yet." : undefined}
        disabled={!light.changed}
        onApply={light.apply}
        onReset={reset && (() => light.edit(reset))}
        onDiscard={light.changed ? light.discard : undefined}
      />
    </Panel>
  );
}
