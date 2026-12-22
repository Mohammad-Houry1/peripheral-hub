import React from "react";
import { Switch } from "@mantine/core";
import { hinted } from "../../../components/hinted";
import css from "../../../App.module.css";

export default function LightsSwitch({
  hint,
  status,
  device,
  checked,
  onChange,
}) {
  return (
    <div className={css.settingRow}>
      <div>
        <strong>{hinted("Control these lights", hint)}</strong>
        <p>{status}</p>
      </div>
      <Switch
        aria-label={`Control ${device} lights`}
        checked={checked}
        onChange={(e) => onChange(e.currentTarget.checked)}
      />
    </div>
  );
}
