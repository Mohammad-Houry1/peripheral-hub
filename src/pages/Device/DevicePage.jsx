import React from "react";
import { Button, Stack } from "@mantine/core";
import { ExternalLink } from "lucide-react";
import { api } from "../../api";
import BatteryLevel from "../../components/BatteryLevel";
import DeviceArt from "../../components/DeviceArt";
import KeyboardControls from "../../components/KeyboardControls";
import KeyPainter from "../../components/KeyPainter";
import MouseLighting from "../../components/MouseLighting";
import Panel from "../../components/Panel";
import Row from "../../components/Row";
import SectionTitle from "../../components/SectionTitle";
import Status from "../../components/Status";
import SwitchRow from "../../components/SwitchRow";
import { shownBattery, time, timeLeft } from "../../readings";
import MouseControls from "./components/MouseControls";
import Standby from "./components/Standby";
import css from "./DevicePage.module.css";

export default function DevicePage({
  device: d,
  reading: r,
  last,
  config,
  estimate,
  save,
  write,
  saveToKeyboard,
  setStandby,
  call,
}) {
  const battery = d.battery && shownBattery(r, last, config);
  const read = r.updated || last?.time;
  return (
    <Stack gap="md">
      <div className={css.columns}>
        <Panel className={css.device}>
          <DeviceArt device={d} config={config} />
          {battery && (
            <BatteryLevel
              name={d.name}
              battery={battery}
              note={
                battery.old ??
                timeLeft(d, r, estimate, true) ??
                "Time left appears after about an hour of wireless use and a 5% drop."
              }
            />
          )}
          <dl className={css.facts}>
            <dt>Status</dt>
            <dd>
              <Status r={r} device={d} />
            </dd>
            <dt>Brand</dt>
            <dd>{d.brand}</dd>
            {d.connection && (
              <>
                <dt>Connection</dt>
                <dd>{d.connection}</dd>
              </>
            )}
            <dt>Reading</dt>
            <dd>{r.status || "Awaiting hardware"}</dd>
            {read > 0 && (
              <>
                <dt>Last read</dt>
                <dd>{time(read)}</dd>
              </>
            )}
          </dl>
        </Panel>
        <Stack gap="md">
          {!d.full && (
            <Panel>
              <SectionTitle title="Settings" />
              <Row text="For this model the app does battery and lights, where it has them. Lights are under Lighting, Other devices. All other settings stay in the maker's own app." />
            </Panel>
          )}
          {d.full && d.id === "mouse" && (
            <>
              <MouseControls
                key={config.profile}
                config={config}
                write={write}
              />
              <MouseLighting
                key={config.profile + " light"}
                write={write}
                config={config}
                save={save}
              />
            </>
          )}
          {d.full && d.id === "keyboard" && (
            <KeyboardControls
              config={config}
              save={save}
              saveToKeyboard={saveToKeyboard}
            />
          )}
          {d.full && d.id === "headset" && (
            <Panel>
              <SectionTitle title="Battery and sound" />
              <SwitchRow
                name="Experimental active queries"
                text="Asks the receiver for battery every 3 minutes, which can interrupt audio. Turned off, readings only arrive when the level changes, roughly every 30 minutes."
                checked={config.headset_queries}
                onChange={(on) => save({ ...config, headset_queries: on })}
              />
              <Standby onApply={setStandby} />
              <Row
                name="Volume, mic and EQ"
                text="These stay in Windows sound settings."
              >
                <Button
                  variant="default"
                  leftSection={<ExternalLink size={16} />}
                  onClick={() => call(() => api.open("sound"))}
                >
                  Open sound settings
                </Button>
              </Row>
            </Panel>
          )}
        </Stack>
      </div>
      {d.full && d.id === "keyboard" && config.kb_effect === "perkey" && (
        <KeyPainter config={config} save={save} />
      )}
    </Stack>
  );
}
