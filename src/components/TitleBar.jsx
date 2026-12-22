import React, { useEffect, useState } from "react";
import { Command, Copy, Minus, Square, X } from "lucide-react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api } from "../api";
import css from "../App.module.css";

// Replaces the Windows title bar (the window is created without one).
export default function TitleBar() {
  const [win] = useState(getCurrentWindow);
  const [max, setMax] = useState(false);
  useEffect(() => {
    const sync = () => win.isMaximized().then(setMax);
    sync();
    const off = win.onResized(sync);
    return () => {
      off.then((f) => f());
    };
  }, [win]);
  return (
    <div className={css.titlebar} data-tauri-drag-region>
      <span className={css.titleMark}>
        <Command size={11} strokeWidth={3} />
      </span>
      <span className={css.titleText}>Peripheral Hub</span>
      <div className={css.windowButtons}>
        <button aria-label="Minimize" onClick={() => win.minimize()}>
          <Minus size={16} strokeWidth={1.6} />
        </button>
        <button
          aria-label={max ? "Restore" : "Maximize"}
          onClick={() => win.toggleMaximize()}
        >
          {max ? (
            <Copy size={12} strokeWidth={1.8} />
          ) : (
            <Square size={12} strokeWidth={1.8} />
          )}
        </button>
        <button
          className={css.closeButton}
          aria-label="Close to tray"
          onClick={() => api.close()}
        >
          <X size={17} strokeWidth={1.6} />
        </button>
      </div>
    </div>
  );
}
