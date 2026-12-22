import React, { useState } from "react";
import { Button, Group, Select } from "@mantine/core";
import { hinted } from "../../../components/hinted";
import { lastSent } from "../../../sent";

export default function Standby({ onApply }) {
  const [minutes, setMinutes] = useState(() =>
    String(lastSent().Standby ?? 15),
  );
  return (
    <Group align="end" mb="md">
      <Select
        label={hinted(
          "Turn off when idle",
          "The headset powers itself off after this long without use. Press its power button to turn it back on.",
        )}
        data={[
          ...["5", "15", "30", "45", "60"].map((v) => ({
            value: v,
            label: `${v} minutes`,
          })),
          { value: "0", label: "Never" },
        ]}
        value={minutes}
        onChange={(v) => setMinutes(v || "15")}
        flex={1}
      />
      <Button variant="light" onClick={() => onApply(+minutes)}>
        Apply
      </Button>
    </Group>
  );
}
