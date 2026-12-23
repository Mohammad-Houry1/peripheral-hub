import React from "react";
import css from "./Panel.module.css";

export default function Panel({ children, className = "" }) {
  return <section className={`${css.panel} ${className}`}>{children}</section>;
}
