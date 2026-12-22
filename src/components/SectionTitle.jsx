import React from "react";
import css from "../App.module.css";

export default function SectionTitle({ title, description, action }) {
  return (
    <div className={css.sectionHeader}>
      <div>
        <h2>{title}</h2>
        {description && <p>{description}</p>}
      </div>
      {action}
    </div>
  );
}
