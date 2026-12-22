import React from "react";
import { Alert, Badge, Button, Progress, Stack, Switch } from "@mantine/core";
import { CircleAlert, ExternalLink } from "lucide-react";
import { api } from "../../api";
import { hinted } from "../../components/hinted";
import KeyboardControls from "../../components/KeyboardControls";
import KeyPainter from "../../components/KeyPainter";
import MouseLighting from "../../components/MouseLighting";
import PageHeading from "../../components/PageHeading";
import Panel from "../../components/Panel";
import SectionTitle from "../../components/SectionTitle";
import Status from "../../components/Status";
import { shownBattery, time, timeLeft } from "../../readings";
import MouseControls from "./components/MouseControls";
import Standby from "./components/Standby";
import css from "../../App.module.css";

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
  go,
}) {
  const battery = shownBattery(r, last, config);
  return (
    <>
      <PageHeading
        title={`${d.brand} ${d.name}`}
        description={d.connection}
        back={() => go("dashboard")}
      />
      <div className={css.detailGrid}>
        <Panel className={css.detailHero}>
          <div className={css.detailStatus}>
            <Status r={r} device={d} />
            <Badge variant="outline" color="gray">
              {d.brand}
            </Badge>
          </div>
          <div className={css.detailImage}>
            {d.image ? (
              <img src={d.image} alt={d.name} />
            ) : (
              <d.icon size={72} color="#1b231e" />
            )}
          </div>
          <h2>{d.name}</h2>
          <p className={css.muted}>{r.status || "Awaiting hardware"}</p>
          {d.battery && (
            <>
              <div className={css.batteryTitle}>
                <span>Battery level</span>
                <strong>{battery.text}</strong>
              </div>
              <Progress
                aria-label={`${d.name} battery`}
                value={battery.value}
                color={battery.color}
                size="lg"
              />
              <p className={css.muted}>
                {battery.old ??
                  timeLeft(d, r, estimate, true) ??
                  "Time left appears after about an hour of wireless use and a 5% drop."}
              </p>
            </>
          )}
          <div className={css.detailMeta}>
            <span>Connection</span>
            <b>{d.connection}</b>
            <span>Last reading</span>
            <b>{time(r.updated || last?.time)}</b>
          </div>
        </Panel>
        <Stack gap="lg">
          {d.id === "mouse" && (
            <>
              <MouseControls write={write} />
              <MouseLighting write={write} config={config} save={save} />
            </>
          )}
          {d.id === "keyboard" && (
            <KeyboardControls
              config={config}
              save={save}
              saveToKeyboard={saveToKeyboard}
            />
          )}
          {d.id === "headset" && (
            <Panel>
              <SectionTitle
                title="Headset"
                description="Battery only. Volume, mic and EQ stay in Windows."
              />
              <Alert color="yellow" icon={<CircleAlert size={18} />}>
                By default the app waits for the receiver to report battery.
                Active queries are experimental and can interrupt audio.
              </Alert>
              <div className={css.settingRow}>
                <div>
                  <strong>
                    {hinted(
                      "Experimental active queries",
                      "The app asks the receiver for battery every 3 minutes. Turned off, readings only arrive when the level changes, roughly every 30 minutes.",
                    )}
                  </strong>
                  <p>Ask the receiver for battery every 3 minutes.</p>
                </div>
                <Switch
                  aria-label="Experimental active queries"
                  checked={config.headset_queries}
                  onChange={(e) =>
                    save({
                      ...config,
                      headset_queries: e.currentTarget.checked,
                    })
                  }
                />
              </div>
              <Standby onApply={setStandby} />
              <Button
                variant="light"
                color="lime"
                leftSection={<ExternalLink size={16} />}
                onClick={() => call(api.sound)}
              >
                Open Windows sound settings
              </Button>
            </Panel>
          )}
        </Stack>
      </div>
      {d.id === "keyboard" && config.kb_effect === "perkey" && (
        <div className={css.fullRow}>
          <KeyPainter config={config} save={save} />
        </div>
      )}
    </>
  );
}
