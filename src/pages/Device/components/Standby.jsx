import React, { useState } from "react";
import { Button, Select } from "@mantine/core";
import Row from "../../../components/Row";
import { lastSent } from "../../../sent";

export default function Standby({ onApply }) {
  const [minutes, setMinutes] = useState(() =>
    String(lastSent().Standby ?? 15),
  );
  return (
    <Row
      name="Turn off when idle"
      text="The headset powers itself off after this long without use. Press its power button to turn it back on."
    >
      <Select
        aria-label="Turn off when idle"
        data={[
          ...["5", "15", "30", "45", "60"].map((v) => ({
            value: v,
            label: `${v} minutes`,
          })),
          { value: "0", label: "Never" },
        ]}
        value={minutes}
        onChange={(v) => setMinutes(v || "15")}
      />
      <Button flex="none" onClick={() => onApply(+minutes)}>
        Apply
      </Button>
    </Row>
  );
}
