export const clock = (t) =>
  t
    ? new Date(t * 1000).toLocaleTimeString([], {
        hour: "2-digit",
        minute: "2-digit",
      })
    : "—";
export const time = (t) =>
  t
    ? new Date(t * 1000).toLocaleString([], {
        month: "short",
        day: "numeric",
        hour: "2-digit",
        minute: "2-digit",
      })
    : "—";
const ago = (t) => {
  const min = Math.max(1, Math.round((Date.now() / 1000 - t) / 60));
  if (min < 60) return `${min} min ago`;
  return min < 1440
    ? `${Math.round(min / 60)} h ago`
    : `${Math.round(min / 1440)} d ago`;
};
// Measured from discharge history once there is enough of it, otherwise from the maker's rating.
export const timeLeft = (d, r, est, long) => {
  if (est != null) return `About ${est.toFixed(1)} h left`;
  if (!d.ratedHours || r.percent == null || r.cable !== false) return null;
  const h = Math.round((r.percent * d.ratedHours) / 100);
  return long
    ? `About ${h} h left, based on the ${d.ratedHours} h rating. A measured estimate replaces it after about an hour of use and a 5% drop.`
    : `About ${h} h left (rated)`;
};
const batteryColor = (p, c) =>
  p == null
    ? "gray.5"
    : p <= c.critical
      ? "red"
      : p <= c.low
        ? "yellow"
        : "lime";
// The battery level to show: the live one, or the last recorded one in gray.
export const shownBattery = (r, last, config) => {
  const known = r.percent ?? last?.percent;
  return {
    text: known == null ? "—" : `${known}%`,
    value: known ?? 0,
    color: batteryColor(r.percent, config),
    old: r.percent == null && last ? `Last known, ${ago(last.time)}` : null,
  };
};
export const infoStatus = (r, device) =>
  !r.present
    ? "Not detected"
    : r.paused
      ? "Paused"
      : device.battery && r.percent == null
        ? "Awaiting data"
        : "Connected";
// "info" notices are answers to your own commands; the rest are news about a device.
export const isAlert = (n) => n.kind !== "info";
