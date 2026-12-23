import React from "react";
import { Tooltip } from "@mantine/core";
import { Info } from "lucide-react";
import css from "./hinted.module.css";

function Hint({ children }) {
  return (
    <Tooltip label={children} multiline w={280} withArrow>
      <span className={css.hint} tabIndex={0} role="img" aria-label={children}>
        <Info size={14} />
      </span>
    </Tooltip>
  );
}
export const hinted = (label, hint) => (
  <span className={css.hintLabel}>
    {label} <Hint>{hint}</Hint>
  </span>
);
