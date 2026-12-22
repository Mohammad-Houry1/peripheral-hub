import React from "react";
import { Progress } from "@mantine/core";
import { ArrowRight, Battery, BatteryCharging, Usb, Wifi } from "lucide-react";
import Status from "../../../components/Status";
import { clock, shownBattery, timeLeft } from "../../../readings";
import css from "../../../App.module.css";

export default function DeviceCard({
  device: d,
  reading: r,
  last,
  estimate,
  config,
  onOpen,
}) {
  const Icon = d.icon;
  const battery = shownBattery(r, last, config);
  return (
    <article className={css.deviceCard}>
      <div className={css.deviceTop}>
        <div className={css.deviceIcon} style={{ color: d.accent }}>
          <Icon size={22} />
        </div>
        <Status r={r} device={d} />
      </div>
      <div className={css.productImage} data-device={d.id}>
        {d.image ? (
          <img src={d.image} alt={`${d.brand} ${d.name}`} />
        ) : (
          <Icon size={72} color="#1b231e" />
        )}
      </div>
      <div className={css.deviceInfo}>
        <span className={css.brand}>{d.brand}</span>
        <h3>{d.name}</h3>
        <div className={css.connection}>
          {d.battery ? <Wifi size={14} /> : <Usb size={14} />} {d.connection}
        </div>
      </div>
      <div className={css.batteryBlock}>
        {d.battery ? (
          <>
            <div className={css.batteryTitle}>
              <span>
                {r.cable ? (
                  <BatteryCharging size={17} />
                ) : (
                  <Battery size={17} />
                )}{" "}
                Battery
              </span>
              <strong>{battery.text}</strong>
            </div>
            <Progress
              aria-label={`${d.name} battery`}
              color={battery.color}
              value={battery.value}
              size={6}
              radius="xl"
            />
            <div className={css.batteryNote}>
              {r.percent == null
                ? battery.old || r.status || "Waiting for telemetry"
                : (timeLeft(d, r, estimate) ??
                  (r.cable
                    ? "Cable connected"
                    : "Last read " + clock(r.updated)))}
            </div>
          </>
        ) : (
          <>
            <div className={css.batteryTitle}>
              <span>
                <Usb size={17} /> Power
              </span>
              <strong className={css.wired}>Wired</strong>
            </div>
            <div className={css.wireBar} />
            <div className={css.batteryNote}>
              {r.status || "No battery required"}
            </div>
          </>
        )}
      </div>
      <button className={css.deviceButton} onClick={onOpen}>
        Device settings <ArrowRight size={18} />
      </button>
    </article>
  );
}
