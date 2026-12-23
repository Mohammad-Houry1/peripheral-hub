import React from "react";
import css from "./Logo.module.css";

// The app icon as a key: its legend shines in --light.
export default function Logo() {
  return (
    <svg className={css.logo} viewBox="40 40 176 176" aria-hidden="true">
      <path d="M60 82h44v92H60zM116 82h80v36h-80zM116 138h80v36h-80z" />
      <circle cx="196" cy="62" r="9" />
    </svg>
  );
}
