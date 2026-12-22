import React from "react";
import { ArrowLeft } from "lucide-react";
import css from "../App.module.css";

export default function PageHeading({ title, description, back }) {
  return (
    <div className={css.pageHeading}>
      {back && (
        <button className={css.back} onClick={back}>
          <ArrowLeft size={16} /> All devices
        </button>
      )}
      <h1>
        {title}
        <span>.</span>
      </h1>
      <p>{description}</p>
    </div>
  );
}
