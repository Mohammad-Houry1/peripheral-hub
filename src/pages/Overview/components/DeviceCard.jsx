import React from "react";
import { Button } from "@mantine/core";
import BatteryLevel from "../../../components/BatteryLevel";
import DeviceArt from "../../../components/DeviceArt";
import Status from "../../../components/Status";
import { clock, shownBattery, timeLeft } from "../../../readings";
import css from "./DeviceCard.module.css";

export default function DeviceCard({
  device: d,
  reading: r,
  last,
  estimate,
  config,
  onOpen,
}) {
  const battery = d.battery && shownBattery(r, last, config);
  return (
    <article className={css.deviceCard}>
      <Status r={r} device={d} />
      <DeviceArt device={d} config={config} />
      <div className={css.name}>
        <h3>{d.name}</h3>
        <p>{[d.brand, d.connection].filter(Boolean).join(", ")}</p>
      </div>
      <BatteryLevel
        name={d.name}
        battery={battery}
        note={
          !battery
            ? r.status || "No battery required"
            : r.percent == null
              ? battery.old || r.status || "Waiting for telemetry"
              : (timeLeft(d, r, estimate) ??
                (r.cable ? "Cable connected" : "Last read " + clock(r.updated)))
        }
      />
      <Button variant="default" mt="auto" onClick={onOpen}>
        Device settings
      </Button>
    </article>
  );
}
