import React from "react";
import { Switch } from "@mantine/core";
import Row from "./Row";

export default function SwitchRow({
  name,
  hint,
  text,
  onChange,
  children,
  ...rest
}) {
  return (
    <Row name={name} hint={hint} text={text}>
      {children}
      <Switch
        aria-label={name}
        onChange={(e) => onChange(e.currentTarget.checked)}
        {...rest}
      />
    </Row>
  );
}
