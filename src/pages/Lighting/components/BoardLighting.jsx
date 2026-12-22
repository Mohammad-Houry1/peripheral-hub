import React, { useState } from "react";
import Panel from "../../../components/Panel";
import SectionTitle from "../../../components/SectionTitle";
import { withZone, zoneLabel } from "../../../lighting";
import LightsSwitch from "./LightsSwitch";
import ZoneEditor from "./ZoneEditor";
import css from "../../../App.module.css";

export default function BoardLighting({ config, save, board, zones }) {
  const [picked, setPicked] = useState(0);
  const { name } = zones[picked];
  return (
    <Panel>
      <SectionTitle
        title="Motherboard lighting"
        description="Case fans and strips plugged into the motherboard, and the board's own lights."
      />
      <LightsSwitch
        hint="While the app runs, it sends each zone's color to the motherboard. Nothing is saved to the board. Turning this off leaves the last colors on until the PC restarts or another app changes them."
        status={config.board_rgb || !board.present ? board.status : "Off"}
        device="motherboard"
        checked={config.board_rgb}
        onChange={(on) =>
          save(
            { ...config, board_rgb: on },
            on ? "Motherboard lighting on" : "Motherboard lighting off",
          )
        }
      />
      {config.board_rgb && (
        <>
          <div className={css.zoneGrid}>
            {zones.map((b, i) => {
              const z = config.zones[i];
              const on = z.sync ? config.rgb_enabled : z.effect !== "off";
              return (
                <button
                  key={b.name}
                  className={`${css.profileCard} ${i === picked ? css.profileSelected : ""}`}
                  aria-pressed={i === picked}
                  onClick={() => setPicked(i)}
                >
                  <i
                    className={css.swatch}
                    style={{
                      background: "#" + (z.sync ? config.color : z.color),
                      opacity: on ? 1 : 0.25,
                    }}
                  />
                  <span>
                    <strong>{b.name}</strong>
                    <small>{z.sync ? "Synced" : zoneLabel(z)}</small>
                  </span>
                </button>
              );
            })}
          </div>
          <ZoneEditor
            key={picked}
            name={name}
            config={config}
            zone={config.zones[picked]}
            onSave={(part) => save(withZone(config, picked, part), "")}
          />
        </>
      )}
    </Panel>
  );
}
