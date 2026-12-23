import React from "react";
import { hinted } from "./hinted";
import css from "./Row.module.css";

// One line of a panel: what it is on the left, its control on the right. All controls share one
// width, so they line up from panel to panel.
export default function Row({ name, hint, text, children }) {
  return (
    <div className={css.row}>
      <div className={css.text}>
        {name && <strong>{hint ? hinted(name, hint) : name}</strong>}
        {text && <p>{text}</p>}
      </div>
      {children && <div className={css.control}>{children}</div>}
    </div>
  );
}
