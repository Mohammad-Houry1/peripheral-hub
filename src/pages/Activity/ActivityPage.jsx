import React, { useState } from "react";
import { Button, Group, SegmentedControl, Stack } from "@mantine/core";
import { api } from "../../api";
import NoticeList from "../../components/NoticeList";
import Panel from "../../components/Panel";
import SectionTitle from "../../components/SectionTitle";
import { isAlert } from "../../readings";
import BatteryChart from "./components/BatteryChart";

export default function ActivityPage({ notices, history, low, call }) {
  const [show, setShow] = useState("alerts");
  return (
    <Stack gap="md">
      <Panel>
        <BatteryChart history={history} low={low} />
      </Panel>
      <Panel>
        <SectionTitle
          title="Notifications"
          action={
            <Group gap="xs">
              <Button
                variant="default"
                onClick={() => call(api.test, "Notification test requested")}
              >
                Send a test
              </Button>
              <SegmentedControl
                w={280}
                aria-label="What to show"
                data={[
                  { value: "alerts", label: "Alerts" },
                  { value: "all", label: "Everything" },
                ]}
                value={show}
                onChange={setShow}
              />
            </Group>
          }
        />
        <NoticeList
          notices={notices
            .filter((n) => show === "all" || isAlert(n))
            .slice(0, 30)}
        />
      </Panel>
    </Stack>
  );
}
