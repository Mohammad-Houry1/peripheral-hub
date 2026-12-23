import React, { useEffect, useRef, useState } from "react";
import { ActionIcon, Button, NumberInput, Stack } from "@mantine/core";
import { Download } from "lucide-react";
import { version } from "../../../package.json";
import { api } from "../../api";
import Panel from "../../components/Panel";
import Row from "../../components/Row";
import SectionTitle from "../../components/SectionTitle";
import SwitchRow from "../../components/SwitchRow";
import { same } from "../../sent";
import BackupPanel from "./components/BackupPanel";
import ReportPanel from "./components/ReportPanel";
import ShortcutsPanel from "./components/ShortcutsPanel";

export default function SettingsPage({
  config,
  save,
  call,
  restore,
  update,
  latest,
}) {
  const saved = {
    low: config.low,
    critical: config.critical,
    interval: config.interval,
  };
  const [draft, setDraft] = useState(saved);
  // A save coming back updates only the fields you haven't changed since.
  const before = useRef(saved);
  useEffect(() => {
    const old = before.current;
    before.current = saved;
    setDraft((d) =>
      Object.fromEntries(
        Object.entries(saved).map(([k, v]) => [k, d[k] === old[k] ? v : d[k]]),
      ),
    );
  }, [saved.low, saved.critical, saved.interval]);
  const patch = (key, v) => setDraft((x) => ({ ...x, [key]: v }));
  // A whole-number field and the message under it when its value can't be saved.
  const field = (key, min, max) => ({
    min,
    max,
    allowDecimal: false,
    value: draft[key],
    onChange: (v) => patch(key, v),
    error:
      !(
        Number.isInteger(draft[key]) &&
        draft[key] >= min &&
        draft[key] <= max
      ) && `Enter a number from ${min} to ${max}`,
  });
  const low = field("low", 5, 90);
  const critical = field("critical", 1, Math.max(1, (draft.low || 90) - 1));
  const interval = field("interval", 60, 600);
  // Numbers save when you leave the field or stop typing.
  const ready =
    !same(draft, saved) && !low.error && !critical.error && !interval.error;
  const commit = () => ready && save({ ...config, ...draft }, "Settings saved");
  useEffect(() => {
    if (!ready) return;
    const id = setTimeout(commit, 1000);
    return () => clearTimeout(id);
  }, [draft, config]);
  return (
    <Stack gap="md">
      <Panel>
        <SectionTitle
          title="Battery alerts"
          description="One alert each time a battery crosses a threshold."
        />
        <Row
          name="Low battery (%)"
          text="You get one notification when a battery drops to this level."
        >
          <NumberInput aria-label="Low battery (%)" {...low} onBlur={commit} />
        </Row>
        <Row
          name="Critical (%)"
          text="A second notification when the battery gets this low."
        >
          <NumberInput
            aria-label="Critical (%)"
            {...critical}
            onBlur={commit}
          />
        </Row>
        <Row
          name="Scan interval (seconds)"
          text="How often to look for devices and read the mouse battery."
        >
          <NumberInput
            aria-label="Scan interval (seconds)"
            {...interval}
            onBlur={commit}
          />
        </Row>
        <SwitchRow
          name="Mute notifications"
          text="No Windows notifications. Alerts still appear in Activity."
          checked={config.quiet}
          onChange={(quiet) =>
            save(
              { ...config, quiet },
              quiet ? "Notifications muted" : "Notifications on",
            )
          }
        />
      </Panel>
      <Panel>
        <SectionTitle title="Application" />
        <SwitchRow
          name="Launch at Windows startup"
          text="Run in the tray without opening the dashboard."
          checked={config.startup}
          onChange={(startup) =>
            save(
              { ...config, startup },
              startup ? "Starts with Windows" : "Won't start with Windows",
            )
          }
        />
        <SwitchRow
          name="Check for updates"
          text={`Version ${version}. ${
            update
              ? `Version ${update} is available.`
              : config.check_updates && latest
                ? "You have the newest version."
                : "Asks GitHub once a day when you open the app."
          }`}
          checked={config.check_updates}
          onChange={(check_updates) =>
            save(
              { ...config, check_updates },
              check_updates ? "Update checks on" : "Update checks off",
            )
          }
        >
          {update && (
            <ActionIcon
              aria-label={`Download version ${update}`}
              onClick={() => call(() => api.open("download"))}
            >
              <Download size={16} />
            </ActionIcon>
          )}
        </SwitchRow>
        <Row
          name="Hide to tray"
          text="Closes this window. Monitoring keeps running in the tray."
        >
          <Button variant="default" onClick={() => call(api.close)}>
            Hide
          </Button>
        </Row>
        <Row name="Quit" text="Stops monitoring until you open the app again.">
          <Button variant="default" onClick={() => call(api.quit)}>
            Quit application
          </Button>
        </Row>
      </Panel>
      <ShortcutsPanel config={config} save={save} />
      <BackupPanel call={call} restore={restore} />
      <ReportPanel call={call} />
    </Stack>
  );
}
