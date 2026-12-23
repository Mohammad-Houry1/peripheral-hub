import React, { useEffect, useState } from "react";
import { Button, SegmentedControl } from "@mantine/core";
import { api } from "../../../api";
import Panel from "../../../components/Panel";
import Row from "../../../components/Row";
import SectionTitle from "../../../components/SectionTitle";
import SliderRow from "../../../components/SliderRow";
import SwitchRow from "../../../components/SwitchRow";
import { fanHeat } from "../../../devices";

// `lowest` is the slowest the fans go. Sliders apply on release.
export default function FanControl({
  fans,
  lowest,
  running,
  persist,
  call,
  ask,
}) {
  const [draft, setDraft] = useState(fans);
  const [starting, setStarting] = useState(false);
  useEffect(() => setDraft(fans), [fans]);
  const save = (part) => {
    setDraft((d) => ({ ...d, ...part }));
    return persist((now) => ({ fans: { ...now.fans, ...part } }), true);
  };
  const apply = (part) => call(() => save(part), "Settings saved");
  const start = async (fn) => {
    setStarting(true);
    await call(fn, "Fan control on");
    setStarting(false);
  };
  const turn = (on) =>
    on
      ? ask({
          title: "Control the graphics card's fans?",
          body: "Windows then asks for permission. Don't control the same fans with another program, such as MSI Afterburner. If you turn this off or exit the app, the card controls its fans again.",
          action: () =>
            start(async () => {
              await save({ on });
              try {
                await api.startFans();
              } catch (e) {
                await save({ on: false });
                throw e;
              }
            }),
        })
      : call(() => save({ on }), "The card controls its fans again");
  const curve = (i, value) =>
    draft.curve.map((old, at) => (at === i ? value : old));
  return (
    <Panel>
      <SectionTitle title="Fan control" />
      <SwitchRow
        name="Control the fan speed"
        text="When this is off, the card decides by itself."
        checked={fans.on}
        disabled={starting}
        onChange={turn}
      />
      {fans.on && !running && (
        <Row
          name="Windows needs your OK"
          text="It asks each time the app starts. Until then the card controls its own fans."
        >
          <Button loading={starting} onClick={() => start(api.startFans)}>
            Continue
          </Button>
        </Row>
      )}
      {fans.on && (
        <>
          <Row
            name="Speed"
            text="Above 70°C the fans always speed up, and from 85°C they run at full speed, whatever you choose here."
          >
            <SegmentedControl
              aria-label="Speed"
              data={[
                { value: "heat", label: "By temperature" },
                { value: "one", label: "One speed" },
              ]}
              value={draft.by_heat ? "heat" : "one"}
              onChange={(v) => apply({ by_heat: v === "heat" })}
            />
          </Row>
          {draft.by_heat ? (
            fanHeat.map((heat, i) => (
              <SliderRow
                key={heat}
                name={`At ${heat}°C`}
                min={lowest}
                value={Math.max(draft.curve[i], lowest)}
                onChange={(v) => setDraft({ ...draft, curve: curve(i, v) })}
                onChangeEnd={(v) => apply({ curve: curve(i, v) })}
              />
            ))
          ) : (
            <SliderRow
              name="Fan speed"
              min={lowest}
              value={Math.max(draft.speed, lowest)}
              onChange={(speed) => setDraft({ ...draft, speed })}
              onChangeEnd={(speed) => apply({ speed })}
            />
          )}
        </>
      )}
    </Panel>
  );
}
