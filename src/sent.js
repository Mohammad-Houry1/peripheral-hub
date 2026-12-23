import { mouseEffects } from "./lighting";

export const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
// The settings store the mouse's values as [{ Polling: 500 }, { Debounce: 8 }].
export const toMap = (list) => Object.assign({}, ...list);
export const toList = (map) =>
  Object.entries(map).map(([k, v]) => ({ [k]: v }));
// The mouse's values the app knows of. Before 0.4 they were remembered in this window only.
export const mouseValues = (config) => ({
  ...lastSent(),
  ...toMap(config.mouse),
});
// What this window remembered then. Damaged or outdated values are dropped, so the fields fall back to their defaults.
export const lastSent = () => {
  const colors = (list) =>
    Array.isArray(list) &&
    list.every((c) => c?.length === 3 && c.every(Number.isInteger));
  try {
    const { Dpi, Lighting, ...rest } =
      JSON.parse(localStorage.getItem("sent")) ?? {};
    return {
      ...Object.fromEntries(
        Object.entries(rest).filter(([, v]) => Number.isInteger(v)),
      ),
      ...(Array.isArray(Dpi?.stages) &&
        Dpi.stages.every(Number.isInteger) &&
        colors(Dpi.colors) &&
        Dpi.stages.length === Dpi.colors.length && { Dpi }),
      ...(colors(Lighting?.colors) &&
        [Lighting.rate, Lighting.brightness, Lighting.wireless ?? 0].every(
          Number.isInteger,
        ) &&
        mouseEffects.some((e) => e.value === String(Lighting.effect)) && {
          Lighting,
        }),
    };
  } catch {
    return {};
  }
};
