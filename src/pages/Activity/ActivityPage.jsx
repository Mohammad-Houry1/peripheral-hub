import React, { useState } from "react";
import { Button, SegmentedControl } from "@mantine/core";
import { Bell } from "lucide-react";
import { api } from "../../api";
import NoticeList from "../../components/NoticeList";
import PageHeading from "../../components/PageHeading";
import Panel from "../../components/Panel";
import SectionTitle from "../../components/SectionTitle";
import { isAlert } from "../../readings";
import BatteryChart from "./components/BatteryChart";
import css from "../../App.module.css";

export default function ActivityPage({ notices, history, low, call }) {
  const [show, setShow] = useState("alerts");
  return (
    <>
      <PageHeading
        title="Activity"
        description="Battery history and device notifications."
      />
      <div className={css.twoCol}>
        <Panel>
          <SectionTitle
            title="Notification log"
            action={
              <Button
                variant="light"
                size="xs"
                leftSection={<Bell size={14} />}
                onClick={() => call(api.test, "Notification test requested")}
              >
                Test
              </Button>
            }
          />
          <SegmentedControl
            size="xs"
            mb="sm"
            aria-label="What to show"
            data={[
              { value: "alerts", label: "Alerts" },
              { value: "all", label: "Everything" },
            ]}
            value={show}
            onChange={setShow}
          />
          <NoticeList
            notices={notices
              .filter((n) => show === "all" || isAlert(n))
              .slice(0, 30)}
          />
        </Panel>
        <Panel>
          <SectionTitle title="Battery history" />
          <BatteryChart history={history} low={low} />
        </Panel>
      </div>
    </>
  );
}
