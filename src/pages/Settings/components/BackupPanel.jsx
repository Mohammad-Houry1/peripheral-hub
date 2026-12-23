import React, { useRef } from "react";
import { Button, FileButton } from "@mantine/core";
import { api } from "../../../api";
import Panel from "../../../components/Panel";
import Row from "../../../components/Row";
import SectionTitle from "../../../components/SectionTitle";

const read = async (file) => {
  try {
    const { app, settings } = JSON.parse(await file.text());
    if (app === "Peripheral Hub" && Array.isArray(settings.profiles))
      return settings;
  } catch {
    // Not JSON, or not ours.
  }
  throw new Error(`${file.name} isn't a Peripheral Hub backup`);
};
export default function BackupPanel({ call, restore }) {
  // Lets you pick the same file twice in a row.
  const reset = useRef(null);
  return (
    <Panel>
      <SectionTitle title="Backup" />
      <Row
        name="Save"
        text="All settings and profiles in one file. Battery history isn't included."
      >
        <Button
          variant="default"
          onClick={() => call(api.backup, "Backup saved")}
        >
          Save a backup
        </Button>
      </Row>
      <Row name="Restore" text="Replaces your settings and profiles.">
        <FileButton
          accept=".json,application/json"
          resetRef={reset}
          onChange={(file) => {
            reset.current?.();
            if (file) call(async () => restore(await read(file)));
          }}
        >
          {(props) => (
            <Button {...props} variant="default">
              Restore a backup
            </Button>
          )}
        </FileButton>
      </Row>
    </Panel>
  );
}
