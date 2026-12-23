import React from "react";
import css from "./CardGrid.module.css";

export default function CardGrid({ children }) {
  return <div className={css.grid}>{children}</div>;
}
