import React, { useEffect, useState } from "react";
import { Button } from "@mantine/core";
import { api } from "../../../api";
import Panel from "../../../components/Panel";
import Row from "../../../components/Row";
import SectionTitle from "../../../components/SectionTitle";
import css from "./ReportPanel.module.css";

export default function ReportPanel({ call }) {
  const [report, setReport] = useState("");
  useEffect(() => {
    call(async () => setReport(await api.report()));
  }, []);
  return (
    <Panel>
      <SectionTitle title="Hardware report" />
      <Row
        name="Something isn't recognized?"
        text="Send this to whoever helps you. It lists your graphics card, motherboard and USB devices, without serial numbers or your name."
      >
        <Button
          variant="default"
          disabled={!report}
          onClick={() =>
            call(() => navigator.clipboard.writeText(report), "Report copied")
          }
        >
          Copy report
        </Button>
      </Row>
      <pre
        className={css.report}
        role="region"
        aria-label="Hardware report"
        tabIndex={0}
      >
        {report}
      </pre>
    </Panel>
  );
}
