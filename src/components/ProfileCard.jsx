import React from "react";
import { effectName } from "../lighting";
import { toMap } from "../sent";
import LightCard from "./LightCard";

export default function ProfileCard({ profile: p, active, onClick, children }) {
  const { Dpi } = toMap(p.mouse);
  return (
    <LightCard
      color={p.color}
      lit={p.rgb_enabled}
      name={p.name}
      text={[
        p.rgb_enabled
          ? `${effectName(p.kb_effect)} ${p.brightness}%`
          : "LEDs off",
        Dpi && `${Dpi.stages[Dpi.active - 1]} DPI`,
      ]
        .filter(Boolean)
        .join(", ")}
      selected={active}
      onClick={onClick}
    >
      {children}
    </LightCard>
  );
}
