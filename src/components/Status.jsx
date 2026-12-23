import React from "react";
import { infoStatus } from "../readings";
import css from "./Status.module.css";

export default function Status({ r, device }) {
  const s = infoStatus(r, device);
  return (
    <span className={css.status} data-state={s}>
      <i />
      {s}
    </span>
  );
}
