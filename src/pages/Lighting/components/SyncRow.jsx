import React from "react";
import { Switch } from "@mantine/core";
import css from "../../../App.module.css";

export default function SyncRow({ name, text, ...rest }) {
  return (
    <div className={css.settingRow}>
      <div>
        <strong>{name}</strong>
        <p>{text}</p>
      </div>
      <Switch aria-label={`Sync ${name}`} {...rest} />
    </div>
  );
}
