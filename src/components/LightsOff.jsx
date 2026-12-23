import React from "react";
import { LightbulbOff } from "lucide-react";
import { toMap } from "../sent";
import Banner from "./Banner";

export default function LightsOff({ config, parts, snapshot }) {
  // Without the app controlling a light, it couldn't turn it back on, so it leaves it alone.
  const lit = [
    parts.board && !config.board_rgb && "motherboard",
    parts.gpu && !config.gpu_rgb && "graphics card",
    parts.mouse &&
      !config.sync_mouse &&
      !toMap(config.mouse).Lighting &&
      "mouse",
    !config.devices_rgb && snapshot.devices?.length > 0 && "other devices",
  ].filter(Boolean);
  return (
    <Banner icon={LightbulbOff}>
      <b>{lit.length ? "The app's lights are off." : "All lights are off."}</b>
      {lit.length > 0 &&
        ` Not set up in the app, so still on: ${lit.join(", ")}. Turn on control or sync for them under Lighting.`}
    </Banner>
  );
}
