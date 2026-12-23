import React from "react";
import css from "./SectionTitle.module.css";

export default function SectionTitle({ title, description, action }) {
  return (
    <div className={css.sectionTitle}>
      <div>
        <h2>{title}</h2>
        {description && <p>{description}</p>}
      </div>
      {action}
    </div>
  );
}
