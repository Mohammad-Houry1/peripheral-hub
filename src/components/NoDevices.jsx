import React from "react";
import { Usb } from "lucide-react";
import hardware from "../hardware.json";
import Panel from "./Panel";
import css from "../App.module.css";

const kinds = {
  mouse: "mouse",
  headset: "headset",
  keyboard: "keyboard",
  board: "motherboard lights",
  gpu: "graphics card light",
};
export default function NoDevices({ title = "No supported devices found" }) {
  return (
    <Panel className={css.pcLights}>
      <div className={css.empty}>
        <Usb size={26} />
        <strong>{title}</strong>
        <span>
          This version works with the hardware below. Plug one in and press
          Refresh.
        </span>
        {Object.entries(kinds).flatMap(([id, kind]) =>
          hardware[id].map((m) => (
            <span key={m.name}>{`${m.brand} ${m.name} ${kind}`}</span>
          )),
        )}
      </div>
    </Panel>
  );
}
