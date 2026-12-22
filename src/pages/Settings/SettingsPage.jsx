import React, { useEffect, useRef, useState } from "react";
import { ActionIcon, Button, NumberInput, Switch, Table } from "@mantine/core";
import { Minus, Power } from "lucide-react";
import { api } from "../../api";
import { hinted } from "../../components/hinted";
import PageHeading from "../../components/PageHeading";
import Panel from "../../components/Panel";
import SectionTitle from "../../components/SectionTitle";
import { same } from "../../sent";
import css from "../../App.module.css";

export default function SettingsPage({ config, save, inventory, call }) {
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
    <>
      <PageHeading
        title="Settings"
        description="Control notification thresholds, background service and hardware diagnostics."
      />
      <div className={css.twoCol}>
        <Panel>
          <SectionTitle
            title="Battery alerts"
            description="One alert each time a battery crosses a threshold."
          />
          <div className={css.twoFields}>
            <NumberInput
              label={hinted(
                "Low battery (%)",
                "You get one notification when a battery drops to this level.",
              )}
              {...low}
              onBlur={commit}
            />
            <NumberInput
              label={hinted(
                "Critical (%)",
                "A second notification when the battery gets this low.",
              )}
              {...critical}
              onBlur={commit}
            />
          </div>
          <NumberInput
            mt="md"
            label="Scan interval (seconds)"
            description="How often to look for devices and read the mouse battery."
            {...interval}
            onBlur={commit}
          />
          <div className={css.settingRow}>
            <div>
              <strong>Mute notifications</strong>
              <p>No Windows notifications. Alerts still appear in Activity.</p>
            </div>
            <Switch
              aria-label="Mute notifications"
              checked={config.quiet}
              onChange={(e) => {
                const quiet = e.currentTarget.checked;
                save(
                  { ...config, quiet },
                  quiet ? "Notifications muted" : "Notifications on",
                );
              }}
            />
          </div>
        </Panel>
        <Panel>
          <SectionTitle
            title="Application"
            description="Closing this window keeps monitoring running in the tray."
          />
          <div className={css.settingRow}>
            <div>
              <strong>Launch at Windows startup</strong>
              <p>Run in the tray without opening the dashboard.</p>
            </div>
            <Switch
              aria-label="Launch at Windows startup"
              checked={config.startup}
              onChange={(e) => {
                const startup = e.currentTarget.checked;
                save(
                  { ...config, startup },
                  startup ? "Starts with Windows" : "Won't start with Windows",
                );
              }}
            />
          </div>

          <div className={css.settingRow}>
            <div>
              <strong>Hide dashboard</strong>
              <p>Close this window. Monitoring continues in the tray.</p>
            </div>
            <ActionIcon
              variant="default"
              size="lg"
              aria-label="Hide dashboard"
              onClick={() => call(api.close)}
            >
              <Minus size={18} />
            </ActionIcon>
          </div>
          <Button
            color="red"
            variant="light"
            leftSection={<Power size={16} />}
            onClick={() => call(api.quit)}
          >
            Quit application
          </Button>
        </Panel>
      </div>
      <Panel className={css.inventory}>
        <SectionTitle
          title="Hardware diagnostics"
          description="Exact device IDs and HID report details; no serial numbers."
        />
        <div className={css.historyTable}>
          <Table>
            <Table.Thead>
              <Table.Tr>
                {[
                  "VID",
                  "PID",
                  "Interface",
                  "Usage page",
                  "Input",
                  "Output",
                  "Feature",
                ].map((x) => (
                  <Table.Th key={x}>{x}</Table.Th>
                ))}
              </Table.Tr>
            </Table.Thead>
            <Table.Tbody>
              {Array.isArray(inventory) &&
                inventory.map((d, i) => (
                  <Table.Tr key={i}>
                    {[
                      d.vid,
                      d.pid,
                      d.interface,
                      d.usage_page,
                      d.input_report_length,
                      d.output_report_length,
                      d.feature_report_length,
                    ].map((v, j) => (
                      <Table.Td key={j}>{v ?? "—"}</Table.Td>
                    ))}
                  </Table.Tr>
                ))}
            </Table.Tbody>
          </Table>
        </div>
      </Panel>
    </>
  );
}
