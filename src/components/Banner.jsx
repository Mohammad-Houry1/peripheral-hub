import React from "react";
import css from "./Banner.module.css";

// A standing note. Mantine's Alert always has role="alert", which screen readers read out at once.
export default function Banner({ icon: Icon, children }) {
  return (
    <div className={css.banner}>
      <Icon size={16} />
      <p>{children}</p>
    </div>
  );
}
