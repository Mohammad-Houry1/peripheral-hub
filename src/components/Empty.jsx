import React from "react";
import css from "./Empty.module.css";

export default function Empty({ title, children }) {
  return (
    <div className={css.empty}>
      <strong>{title}</strong>
      {children}
    </div>
  );
}
