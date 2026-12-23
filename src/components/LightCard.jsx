import React from "react";
import { ColorSwatch } from "@mantine/core";
import css from "./LightCard.module.css";

// Something with a light: its color, what it is and what it's doing. `lit` false dims the color.
// Buttons passed as children sit beside it.
export default function LightCard({
  color,
  lit,
  name,
  text,
  selected,
  onClick,
  children,
}) {
  return (
    <div className={css.card} data-selected={selected || undefined}>
      <button aria-pressed={selected} onClick={onClick}>
        <ColorSwatch color={"#" + color} size={20} opacity={lit ? 1 : 0.25} />
        <span>
          <strong>{name}</strong>
          <small>{text}</small>
        </span>
      </button>
      {children}
    </div>
  );
}
