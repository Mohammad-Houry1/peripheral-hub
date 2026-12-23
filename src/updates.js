import { api } from "./api";

const DAY = 24 * 60 * 60 * 1000;
const parts = (version) => version.split(".").map(Number);
// "0.10.0" is newer than "0.9.1".
export const newer = (a, b) => {
  const [x, y] = [parts(a), parts(b)];
  const i = x.findIndex((n, j) => n !== y[j]);
  return i >= 0 && x[i] > y[i];
};
// The newest released version, asked at most once a day. Null if there's no answer, as when offline.
export const latestVersion = async () => {
  try {
    const known = JSON.parse(localStorage.getItem("latest"));
    if (known?.version && Math.abs(Date.now() - known.at) < DAY)
      return known.version;
  } catch {
    // Damaged: ask again.
  }
  try {
    const [, version] = /^v(\d+\.\d+\.\d+)$/.exec(await api.latest());
    localStorage.setItem("latest", JSON.stringify({ version, at: Date.now() }));
    return version;
  } catch {
    return null;
  }
};
