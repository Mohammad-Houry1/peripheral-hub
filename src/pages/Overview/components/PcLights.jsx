import React from "react";
import CardGrid from "../../../components/CardGrid";
import LightCard from "../../../components/LightCard";
import SectionTitle from "../../../components/SectionTitle";
import { liveDevices, zoneLabel } from "../../../lighting";

export default function PcLights({ parts, config, snapshot, go }) {
  const { board_rgb, gpu, gpu_rgb, devices_rgb } = config;
  const zones = config.zones.slice(0, parts.board?.zones.length);
  const found = snapshot.devices ?? [];
  const lit = liveDevices(snapshot).length;
  const synced = zones.filter((z) => z.sync).length;
  // Off, the problem if there is one, or what the lights are doing.
  const state = (on, reading, doing) =>
    !on ? "Off" : reading?.status === "On" ? doing : reading?.status;
  const lights = [
    {
      tab: "board",
      name: "Motherboard",
      on: board_rgb,
      color: synced || !zones.length ? config.color : zones[0].color,
      text: state(
        board_rgb,
        snapshot.board,
        `${synced} of ${zones.length} zones synced`,
      ),
    },
    {
      tab: "gpu",
      name: "Graphics card",
      on: gpu_rgb,
      color: gpu.sync ? config.color : gpu.color,
      text: state(gpu_rgb, snapshot.gpu, gpu.sync ? "Synced" : zoneLabel(gpu)),
    },
    found.length > 0 && {
      tab: "devices",
      name: "Other devices",
      on: lit > 0,
      color: config.color,
      text: devices_rgb ? `${lit} of ${found.length} lit` : "Off",
    },
  ].filter((l) => l && (parts[l.tab] || l.tab === "devices"));
  if (!lights.length) return null;
  return (
    <section>
      <SectionTitle title="More lights" />
      <CardGrid>
        {lights.map((p) => (
          <LightCard
            key={p.tab}
            color={p.color}
            lit={p.on && !config.lights_off}
            name={p.name}
            text={p.text}
            onClick={() => go("lighting", p.tab)}
          />
        ))}
      </CardGrid>
    </section>
  );
}
