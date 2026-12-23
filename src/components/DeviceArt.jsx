import React from "react";
import { glow, rgbHex } from "../lighting";
import { toMap } from "../sent";
import css from "./DeviceArt.module.css";

// A drawing of the device. Its lights use --light, the color your hardware shows, unless the mouse
// has a look of its own.
export default function DeviceArt({ device: d, config }) {
  const own =
    d.id === "mouse" &&
    !config.sync_mouse &&
    !config.lights_off &&
    toMap(config.mouse).Lighting?.colors[0];
  return (
    <div
      className={css.art}
      role="img"
      aria-label={`${d.brand} ${d.name}`}
      style={own ? { "--light": glow(rgbHex(own)) } : undefined}
      dangerouslySetInnerHTML={{ __html: d.image }}
    />
  );
}
