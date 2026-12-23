import React, { useEffect, useState } from "react";
import { Button, Group, NumberInput, Select, Stack } from "@mantine/core";
import { api } from "../../../api";
import ApplyRow from "../../../components/ApplyRow";
import Panel from "../../../components/Panel";
import Row from "../../../components/Row";
import SectionTitle from "../../../components/SectionTitle";
import SwitchRow from "../../../components/SwitchRow";
import { doing } from "../../../keys";

// Every number a mouse or keyboard can have; see Dial in tuning.rs. Each page shows only its own.
const knobs = {
  polling: {
    name: "Polling rate",
    text: "How many times per second it reports to the PC. Lower rates use a little less battery.",
    label: (v) => `${v} Hz`,
  },
  debounce: {
    name: "Debounce",
    text: "How long a button ignores extra contact after a click. Raise it if one click sometimes counts as two.",
    label: (v) => `${v} ms`,
  },
  sleep: {
    name: "Sleep when idle",
    text: "Move it or click to wake it.",
    label: (v) =>
      v === 0 ? "Never" : `${v} ${v === 1 ? "minute" : "minutes"}`,
  },
  snap: {
    name: "Angle snapping",
    text: "Straightens the lines you draw with the mouse.",
  },
};
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const put = (list, id, value) => [
  ...list.filter((x) => x[0] !== id),
  [id, value],
];
const valueOf = (list, id, now) => list.find((x) => x[0] === id)?.[1] ?? now;
const nothing = { dpi: null, knobs: [], buttons: [] };

// DPI, polling rate, buttons and keys of the mice and keyboards without a page of their own.
export default function DeviceSettings({ device, onApply }) {
  const keyboard = device.id === "keyboard";
  const what = keyboard ? "keyboard" : "mouse";
  const [now, setNow] = useState(null),
    [error, setError] = useState(null),
    // What was chosen here and isn't sent yet, as the device takes it.
    [draft, setDraft] = useState(nothing),
    [key, setKey] = useState(null);
  const read = () => {
    setError(null);
    return api
      .tune(keyboard)
      .then(setNow, (e) => setError(e?.message ?? `${e}`));
  };
  useEffect(() => {
    read();
  }, []);
  if (!now)
    return (
      <Panel>
        <SectionTitle title="Settings" />
        <Row text={error ?? `Reading from the ${what}…`}>
          {error && (
            <Button variant="default" onClick={read}>
              Try again
            </Button>
          )}
        </Row>
      </Panel>
    );
  const [stages, active] = draft.dpi ?? [now.dpi?.stages, now.dpi?.active ?? 0];
  const setStages = (s, a = active) =>
    setDraft((d) => ({ ...d, dpi: [s, Math.min(a, s.length - 1)] }));
  const setButton = (id, does) =>
    setDraft((d) => ({ ...d, buttons: put(d.buttons, id, does) }));
  const does = (b) => valueOf(draft.buttons, b.id, b.does);
  // A device that can't tell what it has gets all that was chosen, also what looks the same.
  const news = (list, mine) =>
    list.filter(
      ([id, v]) => now.silent || mine.find((x) => x.id === id).value !== v,
    );
  const change = {
    dpi:
      draft.dpi &&
      (now.silent || !same(draft.dpi, [now.dpi.stages, now.dpi.active ?? 0]))
        ? draft.dpi
        : null,
    knobs: news(draft.knobs, now.knobs),
    buttons: news(
      draft.buttons,
      now.buttons.map((b) => ({ id: b.id, value: b.does })),
    ),
  };
  const changed = !same(change, nothing);
  const valid =
    !change.dpi ||
    stages.every(
      (x) =>
        now.dpi.stages.includes(x) ||
        (Number.isInteger(x) &&
          x >= now.dpi.least &&
          x <= now.dpi.most &&
          (x - now.dpi.least) % now.dpi.step === 0),
    );
  const reset = () =>
    setDraft({
      dpi: now.dpi && [
        now.dpi.start,
        Math.min(active, now.dpi.start.length - 1),
      ],
      knobs: now.knobs
        .filter((k) => k.options.includes(k.start))
        .map((k) => [k.id, k.start]),
      buttons: now.buttons
        .filter((b) => now.does.includes(b.start))
        .map((b) => [b.id, b.start]),
    });
  const apply = () =>
    onApply(keyboard, change, (next) => {
      // If it didn't take it, the choices stay to be sent again.
      if (!next) return api.tune(keyboard).then(setNow, () => {});
      setNow(next);
      setDraft(nothing);
    });
  // What it does now stays in the list, even if the app can't set it.
  const choices = (b) =>
    [...new Set([...now.does, b.does])].map((d) => ({
      value: String(d),
      label: doing(d, keyboard),
      disabled: !now.does.includes(d),
    }));
  const doesSelect = (b, name) => (
    <Select
      aria-label={name}
      searchable
      allowDeselect={false}
      data={choices(b)}
      value={String(does(b))}
      onChange={(v) => v && setButton(b.id, +v)}
    />
  );
  // Keys are called what they did at first.
  const keyName = (b) => doing(b.start ?? b.does, true);
  const keys = now.buttons.filter((b) => !b.name);
  const picked = keys.find((b) => String(b.id) === key);
  const moved = keys.filter((b) => does(b) !== (b.start ?? b.does));
  const { least, most, step, count } = now.dpi ?? {};
  return (
    <Panel>
      <SectionTitle
        title="Settings"
        description={
          now.silent
            ? `The ${what} can't report its settings. These are the last ones you set here, or what it usually starts with.`
            : `Read from the ${what}.`
        }
      />
      {now.note && <Row text={now.note} />}
      {now.dpi && (
        <Row
          name="DPI sensitivity"
          hint="How far the cursor moves when you move the mouse one inch."
          text={`From ${least} to ${most}, in steps of ${step}.${count[1] > 1 ? " The DPI button on the mouse switches between these stages." : ""}`}
        >
          <Stack gap="xs">
            {stages.map((dpi, i) => (
              <NumberInput
                key={i}
                aria-label={count[1] > 1 ? `Stage ${i + 1}` : "DPI"}
                leftSection={count[1] > 1 ? i + 1 : undefined}
                min={least}
                max={most}
                step={step}
                allowDecimal={false}
                value={dpi}
                onChange={(v) =>
                  setStages(stages.map((x, j) => (i === j ? v : x)))
                }
              />
            ))}
            {count[0] < count[1] && (
              <Group gap="xs" grow>
                <Button
                  variant="default"
                  disabled={stages.length >= count[1]}
                  onClick={() =>
                    setStages([
                      ...stages,
                      Math.min(most, (stages.at(-1) || least) * 2),
                    ])
                  }
                >
                  Add stage
                </Button>
                <Button
                  variant="default"
                  disabled={stages.length <= count[0]}
                  onClick={() => setStages(stages.slice(0, -1))}
                >
                  Remove last
                </Button>
              </Group>
            )}
          </Stack>
        </Row>
      )}
      {now.dpi?.active != null && (
        <Row
          name="Active stage"
          text="The stage the mouse switches to when you apply."
        >
          <Select
            aria-label="Active stage"
            allowDeselect={false}
            value={String(active + 1)}
            onChange={(v) => setStages(stages, v - 1)}
            data={stages.map((_, i) => String(i + 1))}
          />
        </Row>
      )}
      {now.knobs.map((k) => {
        const { name, text, label } = knobs[k.id];
        const value = valueOf(draft.knobs, k.id, k.value);
        const set = (v) =>
          setDraft((d) => ({ ...d, knobs: put(d.knobs, k.id, v) }));
        if (!label)
          return (
            <SwitchRow
              key={k.id}
              name={name}
              text={text}
              checked={value === 1}
              onChange={(on) => set(+on)}
            />
          );
        const options = [...new Set([...k.options, value ?? k.options[0]])];
        return (
          <Row key={k.id} name={name} text={text}>
            <Select
              aria-label={name}
              allowDeselect={false}
              placeholder="Not known"
              data={options
                .sort((a, b) => a - b)
                .map((v) => ({
                  value: String(v),
                  label: label(v),
                  disabled: !k.options.includes(v),
                }))}
              value={value == null ? null : String(value)}
              onChange={(v) => set(+v)}
            />
          </Row>
        );
      })}
      {now.buttons
        .filter((b) => b.name)
        .map((b) => (
          <Row key={b.id} name={b.name}>
            {doesSelect(b, b.name)}
          </Row>
        ))}
      {keys.length > 0 && (
        <Row
          name="Keys"
          text={
            moved
              .map((b) => `${keyName(b)} is now ${doing(does(b), true)}`)
              .join(". ") ||
            "Pick a key, then what it does. Names are those of a US keyboard."
          }
        >
          <Stack gap="xs">
            <Select
              aria-label="Key to change"
              placeholder="Key to change"
              searchable
              data={keys.map((b) => ({
                value: String(b.id),
                label: keyName(b),
              }))}
              value={key}
              onChange={setKey}
            />
            {picked && doesSelect(picked, "What it does")}
          </Stack>
        </Row>
      )}
      {(now.dpi || now.knobs.length > 0 || now.buttons.length > 0) && (
        <ApplyRow
          what={`${what} settings`}
          disabled={!changed || !valid}
          // The second click of a double-click would send it again.
          onApply={(e) => e.detail < 2 && apply()}
          onReset={reset}
          onDiscard={changed ? () => setDraft(nothing) : undefined}
        />
      )}
    </Panel>
  );
}
