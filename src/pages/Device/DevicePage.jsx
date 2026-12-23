import React from "react";
import { Button, Stack } from "@mantine/core";
import { ExternalLink } from "lucide-react";
import { api } from "../../api";
import BatteryLevel from "../../components/BatteryLevel";
import DeviceArt from "../../components/DeviceArt";
import KeyboardControls from "../../components/KeyboardControls";
import KeyPainter from "../../components/KeyPainter";
import LightBar from "../../components/LightBar";
import MouseLighting from "../../components/MouseLighting";
import Panel from "../../components/Panel";
import Row from "../../components/Row";
import SectionTitle from "../../components/SectionTitle";
import Status from "../../components/Status";
import SwitchRow from "../../components/SwitchRow";
import { withDefaultLook } from "../../devices";
import { shownBattery, time, timeLeft } from "../../readings";
import DeviceSettings from "./components/DeviceSettings";
import HeadsetSettings from "./components/HeadsetSettings";
import MouseControls from "./components/MouseControls";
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
  setHeadset,
  tune,
  answers,
  light,
  call,
}) {
  const keyboard = d.full && d.id === "keyboard";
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
          {r.controls?.length > 0 && (
            <HeadsetSettings reading={r} answers={answers} onSet={setHeadset} />
          )}
          {d.tunes && <DeviceSettings device={d} onApply={tune} />}
          {!d.full && (
            <Panel>
              <SectionTitle title="Other settings" />
              <Row text="Lights are under Lighting, Other devices, if the app can control them. Anything not on this page stays in the maker's own app." />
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
          {keyboard && (
            <KeyboardControls
              config={light.config}
              save={light.edit}
              unsaved={light.changed}
              saveToKeyboard={saveToKeyboard}
            />
          )}
          {d.full && d.id === "headset" && (
            <Panel>
              <SectionTitle title="Battery and volume" />
              <SwitchRow
                name="Experimental active queries"
                text="Asks the receiver for battery every 3 minutes, which can interrupt audio. Turned off, readings only arrive when the level changes, roughly every 30 minutes."
                checked={config.headset_queries}
                onChange={(on) => save({ ...config, headset_queries: on })}
              />
              <Row
                name="Volume and microphone"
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
      {keyboard && light.config.kb_effect === "perkey" && (
        <KeyPainter config={light.config} save={light.edit} />
      )}
      {keyboard && (
        <LightBar
          light={light}
          reset={{ ...withDefaultLook(light.config), keys: {} }}
        />
      )}
    </Stack>
  );
}
