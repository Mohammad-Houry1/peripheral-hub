// What a button or key can do, by the numbers in tuning.rs: 256 and up are keys by their HID number.
const names = [
  ..."ABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890",
  ..."Enter,Esc,Backspace,Tab,Space,-,=,[,],\\,# (ISO),;,',`".split(","),
  ",",
  ..."./".split(""),
  "Caps Lock",
  ...Array.from({ length: 12 }, (_, i) => `F${i + 1}`),
  ..."Print Screen,Scroll Lock,Pause,Insert,Home,Page Up,Delete,End,Page Down,Right,Left,Down,Up,Num Lock,Num /,Num *,Num -,Num +,Num Enter".split(
    ",",
  ),
  ...[..."1234567890."].map((n) => `Num ${n}`),
  "\\ (ISO)",
  "Menu",
];
const held = ["Left", "Right"].flatMap((side) =>
  ["Ctrl", "Shift", "Alt", "Windows"].map((key) => `${side} ${key}`),
);
const clicks = [
  "Nothing",
  "Left click",
  "Right click",
  "Middle click",
  "Back",
  "Forward",
  "Switch DPI stage",
  "Scroll up",
  "Scroll down",
];
export const doing = (does, plain) => {
  const key = names[does - 260] ?? held[does - 480];
  if (key) return plain ? key : `Key: ${key}`;
  return clicks[does] ?? "Something else";
};
