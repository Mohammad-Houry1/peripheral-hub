import React from "react";
import { Slider } from "@mantine/core";
import Row from "./Row";
import css from "./Row.module.css";

// A percentage.
export default function SliderRow({ name, hint, value, ...rest }) {
  return (
    <Row name={name} hint={hint}>
      <Slider value={value} label={null} thumbLabel={name} {...rest} />
      <span className={css.value}>{value}%</span>
    </Row>
  );
}
