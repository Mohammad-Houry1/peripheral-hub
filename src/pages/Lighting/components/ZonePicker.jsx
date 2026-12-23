import React, { useState } from "react";
import CardGrid from "../../../components/CardGrid";
import LightCard from "../../../components/LightCard";
import { zoneLabel } from "../../../lighting";
import ZoneEditor from "./ZoneEditor";

// Lights to pick from, as { name, zone }, and the look of the picked one.
export default function ZonePicker({ config, lights, onSave }) {
  const [picked, setPicked] = useState(0);
  const at = Math.min(picked, lights.length - 1);
  return (
    <>
      <CardGrid>
        {lights.map(({ name, zone: z }, i) => (
          <LightCard
            key={name}
            color={z.sync ? config.color : z.color}
            lit={
              !config.lights_off &&
              (z.sync ? config.rgb_enabled : z.effect !== "off")
            }
            name={name}
            text={z.sync ? "Synced" : zoneLabel(z)}
            selected={i === at}
            onClick={() => setPicked(i)}
          />
        ))}
      </CardGrid>
      <ZoneEditor
        key={at}
        name={lights[at].name}
        config={config}
        zone={lights[at].zone}
        onSave={(part) => onSave(at, part)}
      />
    </>
  );
}
