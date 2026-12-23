import React, { useState } from "react";
import { SegmentedControl, Table } from "@mantine/core";
import { useElementSize } from "@mantine/hooks";
import Empty from "../../../components/Empty";
import SectionTitle from "../../../components/SectionTitle";
import css from "./BatteryChart.module.css";
const series = [
  { id: "mouse", label: "Mouse", color: "#f2f2f0" },
  { id: "headset", label: "Headset", color: "#3987e5" },
];
const ranges = [
  { value: "1", label: "24 hours" },
  { value: "7", label: "7 days" },
  { value: "30", label: "30 days" },
];
// A longer silence means the device was asleep or off, so the line breaks there.
const GAP = 45 * 60;
const HEIGHT = 230;
const pad = { top: 12, right: 14, bottom: 24, left: 44 };
const at = (t, options) => new Date(t * 1000).toLocaleString([], options);
const full = {
  month: "short",
  day: "numeric",
  hour: "2-digit",
  minute: "2-digit",
};
const level = (s) => `${s.percent}%${s.cable ? ", cable in" : ""}`;
// Tick times on local clock boundaries: every 6 hours, day or week.
const ticksFor = (days, from, to) => {
  const d = new Date(from * 1000);
  d.setHours(0, 0, 0, 0);
  const ticks = [];
  while (d / 1000 <= to) {
    if (d / 1000 >= from) ticks.push(d / 1000);
    if (days === 1) d.setHours(d.getHours() + 6);
    else d.setDate(d.getDate() + (days === 7 ? 1 : 7));
  }
  return ticks;
};
export default function BatteryChart({ history, low }) {
  const { ref, width } = useElementSize();
  const [range, setRange] = useState("1");
  const [cursor, setCursor] = useState(null);
  const days = +range;
  const to = Date.now() / 1000;
  const from = to - days * 86400;
  const samples = history.filter((s) => s.time >= from);
  const x = (t) =>
    pad.left + ((t - from) / (to - from)) * (width - pad.left - pad.right);
  const y = (p) => pad.top + (1 - p / 100) * (HEIGHT - pad.top - pad.bottom);
  const lines = series.map((s) => {
    const points = samples.filter((p) => p.device === s.id);
    const runs = [];
    points.forEach((p, i) => {
      if (i && p.time - points[i - 1].time <= GAP) runs.at(-1).push(p);
      else runs.push([p]);
    });
    return { ...s, points, runs };
  });
  const times = [...new Set(samples.map((s) => s.time))].sort((a, b) => a - b);
  const nearest = (t) =>
    times.reduce(
      (best, v, i) => (Math.abs(v - t) < Math.abs(times[best] - t) ? i : best),
      0,
    );
  const time = cursor == null ? null : times[nearest(cursor)];
  // Each device's last reading at that moment, unless it was silent by then.
  const readings =
    time == null
      ? []
      : lines.map((l) => ({
          ...l,
          sample: l.points.findLast(
            (p) => p.time <= time && time - p.time <= GAP,
          ),
        }));
  const move = (e) => {
    const px = e.clientX - e.currentTarget.getBoundingClientRect().left;
    const share = (px - pad.left) / (width - pad.left - pad.right);
    setCursor(from + share * (to - from));
  };
  const key = (e) => {
    const step = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
    if (!step) return;
    e.preventDefault();
    const i = time == null ? times.length - 1 : nearest(time) + step;
    setCursor(times[Math.max(0, Math.min(times.length - 1, i))]);
  };
  // The table lists changes only, newest first.
  const changes = lines
    .flatMap((l) =>
      l.points
        .filter(
          (p, i) =>
            !i ||
            p.percent !== l.points[i - 1].percent ||
            p.cable !== l.points[i - 1].cable,
        )
        .map((p) => ({ ...p, label: l.label })),
    )
    .sort((a, b) => b.time - a.time);
  return (
    <>
      <SectionTitle
        title="Battery history"
        action={
          <SegmentedControl
            w={280}
            aria-label="Time range"
            data={ranges}
            value={range}
            onChange={(v) => {
              setRange(v);
              setCursor(null);
            }}
          />
        }
      />
      <div ref={ref} className={css.plot}>
        {!samples.length ? (
          <Empty title="No readings in this period">
            Battery readings appear here as they come in.
          </Empty>
        ) : (
          width > 0 && (
            <svg
              width={width}
              height={HEIGHT}
              role="img"
              aria-label="Battery level over time. Use the left and right arrow keys to read values, or open the table below."
              tabIndex={0}
              onPointerMove={move}
              onPointerLeave={() => setCursor(null)}
              onBlur={() => setCursor(null)}
              onKeyDown={key}
            >
              {[0, 25, 50, 75, 100].map((p) => (
                <g key={p}>
                  <line
                    className={css.grid}
                    x1={pad.left}
                    x2={width - pad.right}
                    y1={y(p)}
                    y2={y(p)}
                  />
                  <text
                    className={css.tick}
                    x={pad.left - 8}
                    y={y(p) + 3}
                    textAnchor="end"
                  >
                    {p}%
                  </text>
                </g>
              ))}
              {ticksFor(days, from, to).map((t) => (
                <text
                  key={t}
                  className={css.tick}
                  x={Math.max(pad.left + 14, Math.min(width - 24, x(t)))}
                  y={HEIGHT - 6}
                  textAnchor="middle"
                >
                  {at(
                    t,
                    days === 1
                      ? { hour: "numeric" }
                      : { month: "short", day: "numeric" },
                  )}
                </text>
              ))}
              <line
                className={css.limit}
                x1={pad.left}
                x2={width - pad.right}
                y1={y(low)}
                y2={y(low)}
              />
              <text className={css.tick} x={pad.left + 4} y={y(low) - 5}>
                Low {low}%
              </text>
              {lines.map((l) => (
                <g key={l.id}>
                  {l.runs.map((run) =>
                    run.length > 1 ? (
                      <polyline
                        key={run[0].time}
                        className={css.line}
                        stroke={l.color}
                        points={run
                          .map((p) => `${x(p.time)},${y(p.percent)}`)
                          .join(" ")}
                      />
                    ) : (
                      <circle
                        key={run[0].time}
                        cx={x(run[0].time)}
                        cy={y(run[0].percent)}
                        r={1.5}
                        fill={l.color}
                      />
                    ),
                  )}
                </g>
              ))}
              {time != null && (
                <line
                  className={css.crosshair}
                  x1={x(time)}
                  x2={x(time)}
                  y1={pad.top}
                  y2={HEIGHT - pad.bottom}
                />
              )}
              {readings.map(
                (l) =>
                  l.sample && (
                    <circle
                      key={l.id}
                      className={css.dot}
                      cx={x(time)}
                      cy={y(l.sample.percent)}
                      r={4}
                      fill={l.color}
                    />
                  ),
              )}
            </svg>
          )
        )}
        {time != null && (
          <div
            className={css.tooltip}
            role="status"
            style={
              x(time) < width / 2
                ? { left: x(time) + 12 }
                : { right: width - x(time) + 12 }
            }
          >
            <small>{at(time, full)}</small>
            {readings.map((l) => (
              <div key={l.id}>
                <i style={{ background: l.color }} />
                <b>{l.sample ? level(l.sample) : "No reading"}</b> {l.label}
              </div>
            ))}
          </div>
        )}
      </div>
      <div className={css.legend}>
        {series.map((s) => (
          <span key={s.id}>
            <i style={{ background: s.color }} />
            {s.label}
          </span>
        ))}
      </div>
      {changes.length > 0 && (
        <details className={css.details}>
          <summary>Show as a table</summary>
          <div className={css.scroll}>
            <Table highlightOnHover>
              <Table.Thead>
                <Table.Tr>
                  <Table.Th>Device</Table.Th>
                  <Table.Th>Battery</Table.Th>
                  <Table.Th>Time</Table.Th>
                </Table.Tr>
              </Table.Thead>
              <Table.Tbody>
                {changes.slice(0, 200).map((s) => (
                  <Table.Tr key={s.device + s.time}>
                    <Table.Td>{s.label}</Table.Td>
                    <Table.Td>{level(s)}</Table.Td>
                    <Table.Td>{at(s.time, full)}</Table.Td>
                  </Table.Tr>
                ))}
              </Table.Tbody>
            </Table>
          </div>
        </details>
      )}
    </>
  );
}
