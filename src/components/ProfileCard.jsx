import React from "react";
import { Check } from "lucide-react";
import { effectName } from "../lighting";
import css from "../App.module.css";

export default function ProfileCard({ profile: p, active, onClick }) {
  return (
    <button
      className={`${css.profileCard} ${active ? css.profileSelected : ""}`}
      onClick={onClick}
    >
      <i
        className={css.swatch}
        style={{ background: "#" + p.color, opacity: p.rgb_enabled ? 1 : 0.25 }}
      />
      <span>
        <strong>{p.name}</strong>
        <small>
          {p.rgb_enabled
            ? `${effectName(p.kb_effect)} · ${p.brightness}%`
            : "LEDs off"}
        </small>
      </span>
      {active && <Check size={16} color="#b9f77f" />}
    </button>
  );
}
