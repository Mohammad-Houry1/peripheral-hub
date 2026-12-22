import React from "react";
import { ChevronRight } from "lucide-react";
import Panel from "../../../components/Panel";
import SectionTitle from "../../../components/SectionTitle";
import { zoneLabel } from "../../../lighting";
import css from "../../../App.module.css";

export default function PcLights({ parts, config, snapshot, go }) {
  const { board_rgb, gpu, gpu_rgb, zones } = config;
  const synced = zones.filter((z) => z.sync).length;
  // Off, the problem if there is one, or what the lights are doing.
  const state = (on, reading, doing) =>
    !on ? "Off" : reading?.status === "On" ? doing : reading?.status;
  const lights = [
    {
      tab: "board",
      name: "Motherboard",
      on: board_rgb,
      color: synced ? config.color : zones[0].color,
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
  ].filter((l) => parts[l.tab]);
  if (!lights.length) return null;
  return (
    <Panel className={css.pcLights}>
      <SectionTitle title="Lights inside your PC" />
      <div className={css.lightGrid}>
        {lights.map((p) => (
          <button
            key={p.tab}
            className={css.profileCard}
            onClick={() => go("lighting", p.tab)}
          >
            <i
              className={css.swatch}
              style={{ background: "#" + p.color, opacity: p.on ? 1 : 0.25 }}
            />
            <span>
              <strong>{p.name}</strong>
              <small>{p.text}</small>
            </span>
            <ChevronRight size={16} />
          </button>
        ))}
      </div>
    </Panel>
  );
}
