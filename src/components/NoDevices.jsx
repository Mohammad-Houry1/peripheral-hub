import React from "react";
import { Button } from "@mantine/core";
import { ExternalLink } from "lucide-react";
import { api } from "../api";
import Empty from "./Empty";
import Panel from "./Panel";

export default function NoDevices({ call }) {
  return (
    <Panel>
      <Empty title="No supported devices found">
        <span>
          The app works with many keyboards, mice, headsets, motherboards and
          graphics cards. Plug one in and press Refresh.
        </span>
        <Button
          variant="default"
          leftSection={<ExternalLink size={16} />}
          onClick={() => call(() => api.open("supported"))}
        >
          See the list
        </Button>
      </Empty>
    </Panel>
  );
}
