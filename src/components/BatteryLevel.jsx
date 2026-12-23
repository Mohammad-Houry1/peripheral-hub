import React from "react";
import { Progress } from "@mantine/core";
import css from "./BatteryLevel.module.css";

// `battery` comes from shownBattery; without one the device is wired.
export default function BatteryLevel({ name, battery, note }) {
  return (
    <div className={css.battery}>
      <strong>{battery ? battery.text : "Wired"}</strong>
      {battery ? (
        <Progress
          aria-label={`${name} battery`}
          value={battery.value}
          color={battery.color}
        />
      ) : (
        <div className={css.noBar} />
      )}
      <p>{note}</p>
    </div>
  );
}
