import React, { useCallback, useEffect, useRef, useState } from "react";
import {
  ActionIcon,
  Alert,
  Button,
  Group,
  Indicator,
  Loader,
  Modal,
  Stack,
  Tooltip,
} from "@mantine/core";
import {
  Activity,
  Bell,
  Check,
  ChevronRight,
  CircleAlert,
  Command,
  Info,
  Layers,
  LayoutGrid,
  Menu,
  Minus,
  Palette,
  RefreshCw,
  Settings2,
} from "lucide-react";
import { api, desktop } from "./api";
import TitleBar from "./components/TitleBar";
import { defaultConfig, describe, emptyReading } from "./devices";
import ErrorBoundary from "./ErrorBoundary";
import { lit } from "./lighting";
import ActivityPage from "./pages/Activity/ActivityPage";
import DevicePage from "./pages/Device/DevicePage";
import LightingPage from "./pages/Lighting/LightingPage";
import OverviewPage from "./pages/Overview/OverviewPage";
import ProfilesPage from "./pages/Profiles/ProfilesPage";
import SettingsPage from "./pages/Settings/SettingsPage";
import { isAlert } from "./readings";
import { remember, same } from "./sent";
import css from "./App.module.css";

const navigation = [
  { id: "dashboard", label: "Overview", icon: LayoutGrid },
  { id: "lighting", label: "Lighting", icon: Palette },
  { id: "profiles", label: "Profiles", icon: Layers },
  { id: "activity", label: "Activity", icon: Activity },
  { id: "settings", label: "Settings", icon: Settings2 },
];
// The hardware found on this PC so far, as { mouse: "Model D Wireless" }.
const storedParts = () => {
  try {
    return JSON.parse(localStorage.getItem("parts")) ?? {};
  } catch {
    return {};
  }
};
export default function App() {
  const [page, setPage] = useState("dashboard"),
    [state, setState] = useState({
      config: defaultConfig,
      snapshot: {
        mouse: emptyReading,
        headset: emptyReading,
        keyboard: emptyReading,
        message: "Connecting to hardware",
      },
      notices: [],
    }),
    [tab, setTab] = useState("sync"),
    [busy, setBusy] = useState(false),
    // The one message on screen: { text, error, pending, title, undo }.
    [toast, setToast] = useState(null),
    [seen, setSeen] = useState(() => +localStorage.getItem("seen") || 0),
    [confirm, setConfirm] = useState(null),
    [mobile, setMobile] = useState(false),
    [history, setHistory] = useState([]),
    [inventory, setInventory] = useState([]),
    [found, setFound] = useState(storedParts);
  const fail = (e) => setToast({ text: e?.message ?? String(e), error: true });
  const clearError = () => setToast((t) => (t?.error ? null : t));
  const pull = useCallback(async () => {
    try {
      const next = await api.dashboard();
      setState((prev) => ({
        ...next,
        config:
          JSON.stringify(prev.config) === JSON.stringify(next.config)
            ? prev.config
            : next.config,
      }));
    } catch (e) {
      fail(e);
    }
  }, []);
  // Remembered values waiting for their command's result, oldest first: { title, undo }.
  const waiting = useRef([]);
  useEffect(() => {
    pull();
    const stop = api.subscribe(pull, (r) => {
      // An Undo offer stays; this result is in Activity too.
      setToast((t) => (t?.undo ? t : r));
      const i = waiting.current.findIndex((w) => w.title === r.title);
      if (i < 0) return;
      const [{ undo }] = waiting.current.splice(i, 1);
      if (r.error) undo();
    });
    return stop;
  }, [pull]);
  useEffect(() => {
    if (page === "activity") api.history().then(setHistory).catch(fail);
    if (page === "settings") api.inventory().then(setInventory).catch(fail);
  }, [
    page,
    state.snapshot.message,
    state.snapshot.mouse?.updated,
    state.snapshot.headset?.updated,
  ]);
  // `success` is the text to show, or { text, undo }.
  const call = async (fn, success) => {
    clearError();
    try {
      await fn();
      await pull();
      if (success) setToast(success.text ? success : { text: success });
    } catch (e) {
      fail(e);
    }
  };
  useEffect(() => {
    if (!toast || toast.error) return;
    const id = setTimeout(() => setToast(null), 8000);
    return () => clearTimeout(id);
  }, [toast]);
  // Hardware commands answer later, through a "hub-result" event that replaces `pending`.
  // `sent` is the { title, action } to remember unless the result with that title is an error.
  const send = (fn, pending, sent) =>
    call(async () => {
      setToast({ text: pending, pending: true });
      const entry = sent && { title: sent.title, undo: remember(sent.action) };
      if (entry) waiting.current.push(entry);
      try {
        await fn();
      } catch (e) {
        waiting.current = waiting.current.filter((w) => w !== entry);
        entry?.undo();
        throw e;
      }
    });
  const refresh = async () => {
    setBusy(true);
    await call(api.refresh, "Refresh requested");
    setBusy(false);
  };
  const go = (p, lightingTab) => {
    setPage(p);
    if (lightingTab) setTab(lightingTab);
    setMobile(false);
    clearError();
  };
  // Changes can come faster than a save returns. Each one is applied to the settings of the save
  // before it, so a second change never undoes the first.
  const unsaved = useRef(null);
  const saving = useRef(0);
  const save = (config, success = "Settings saved") => {
    const headset = config.headset_queries && !state.config.headset_queries;
    const keyboard = config.keyboard_rgb && !state.config.keyboard_rgb;
    const sync = config.sync_mouse && !state.config.sync_mouse;
    const board = config.board_rgb && !state.config.board_rgb;
    const gpu = config.gpu_rgb && !state.config.gpu_rgb;
    const need = headset || keyboard || sync || board || gpu;
    const doSave = () =>
      call(async () => {
        const next = {
          ...(unsaved.current ?? state.config),
          ...Object.fromEntries(
            Object.entries(config).filter(
              ([k, v]) => !same(v, state.config[k]),
            ),
          ),
          ...(config.profile !== state.config.profile && lit(config)),
        };
        unsaved.current = next;
        saving.current += 1;
        try {
          await api.save(next, need);
          await pull();
        } finally {
          saving.current -= 1;
          if (!saving.current) unsaved.current = null;
        }
      }, success);
    if (need)
      setConfirm({
        title: "Enable experimental hardware control?",
        body: [
          (headset || keyboard || sync) &&
            "Close the manufacturer software first.",
          keyboard &&
            "The app then sends your keyboard color live while it runs.",
          headset &&
            "Active headset queries can interrupt audio. If that happens, turn them off and replug the receiver.",
          sync &&
            "Sync writes the closest match to the mouse's memory now and each time keyboard lighting changes.",
          board &&
            "The app then controls your motherboard's lights while it runs. Close SignalRGB and OpenRGB. Gigabyte Control Center can stay open for your fans, but don't use its RGB page.",
          gpu &&
            "The app also controls your graphics card's light while it runs. It only changes the color and saves nothing to the card.",
        ]
          .filter(Boolean)
          .join(" "),
        action: doSave,
      });
    else doSave();
  };
  // Cancelling also resets controls that already show the change.
  const cancel = () => {
    setConfirm(null);
    setState((s) => ({ ...s, config: { ...s.config } }));
  };
  // Asks before the first write to the mouse only.
  const write = (action) => {
    const actions = Object.entries(action).map(([k, v]) => ({ [k]: v }));
    const run = () =>
      send(() => api.mouseWrite(actions), "Sending to the mouse…", {
        title: "Mouse settings",
        action,
      });
    if (localStorage.getItem("mouseWrites")) return run();
    setConfirm({
      title: "Write settings to the mouse?",
      body: "They're saved in the mouse's memory and stay after a restart. The app sends them only after the mouse answers a battery query. The mouse can't confirm them, so check that they took effect. You won't be asked again.",
      action: () => {
        localStorage.setItem("mouseWrites", "ok");
        run();
      },
    });
  };
  const setStandby = (minutes) =>
    setConfirm({
      title: "Change headset auto power-off?",
      body: "The headset must be on. Audio may cut out for a few seconds. The headset keeps the setting and the app reads it back to check.",
      action: () =>
        send(() => api.headsetStandby(minutes), "Sending to the headset…", {
          title: "Headset settings",
          action: { Standby: minutes },
        }),
    });
  const saveToKeyboard = (profile, gameMode, blockAltTab) =>
    setConfirm({
      title: `Save to keyboard profile ${profile}?`,
      body: "This replaces the lighting stored in that profile on the keyboard, with the same commands NGENUITY sends. The profile's key assignments are read and written back unchanged.",
      action: () =>
        send(
          () => api.saveKeyboard(profile, gameMode, blockAltTab),
          "Saving to the keyboard…",
        ),
    });
  const { config, snapshot, notices } = state;
  // Hardware is listed once it has been found, and stays listed while it's unplugged.
  const parts = describe(found);
  const devices = [parts.mouse, parts.headset, parts.keyboard].filter(Boolean);
  const current = devices.find((d) => d.id === page);
  useEffect(() => {
    const now = Object.entries(snapshot)
      .filter(([, r]) => r?.present && r.model)
      .map(([id, r]) => [id, r.model]);
    const next = { ...found, ...Object.fromEntries(now) };
    if (same(next, found)) return;
    localStorage.setItem("parts", JSON.stringify(next));
    setFound(next);
  }, [snapshot, found]);
  const pick = (p) =>
    save({ ...config, profile: p.name, ...lit(p) }, `${p.name} profile on`);
  // Results of your own commands ("info") were already shown when they happened.
  const unread = notices.filter((n) => isAlert(n) && n.time > seen).length;
  const newest = notices[0]?.time || 0;
  useEffect(() => {
    if (page !== "activity" || newest <= seen) return;
    localStorage.setItem("seen", newest);
    setSeen(newest);
  }, [page, newest, seen]);
  const present = devices.filter((d) => snapshot[d.id]?.present).length;
  const nav = (id, label, Icon) => (
    <button
      key={id}
      className={`${css.navItem} ${page === id ? css.active : ""}`}
      aria-current={page === id ? "page" : undefined}
      onClick={() => go(id)}
    >
      <Icon size={19} strokeWidth={1.8} />
      <span>{label}</span>
      {page === id && <span className={css.navIndicator} />}
    </button>
  );
  return (
    <div className={css.app}>
      {desktop && <TitleBar />}
      <div className={css.shell}>
        {mobile && (
          <button
            className={css.overlay}
            aria-label="Close navigation"
            onClick={() => setMobile(false)}
          />
        )}
        <aside className={`${css.sidebar} ${mobile ? css.sidebarOpen : ""}`}>
          <div className={css.logo}>
            <div className={css.logoMark}>
              <Command size={24} strokeWidth={2.5} />
            </div>
            <div>
              <strong>
                peripheral<span>.</span>
              </strong>
              <small>HUB</small>
            </div>
          </div>
          <div className={css.navGroup}>
            <div className={css.navLabel}>WORKSPACE</div>
            {nav("dashboard", "Overview", LayoutGrid)}
            {nav("lighting", "Lighting", Palette)}
            {nav("profiles", "Profiles", Layers)}
            {nav("activity", "Activity", Activity)}
          </div>
          {devices.length > 0 && (
            <div className={css.navGroup}>
              <div className={css.navLabel}>YOUR HARDWARE</div>
              {devices.map((d) => nav(d.id, d.brand + " " + d.name, d.icon))}
            </div>
          )}
          <div className={css.sideBottom}>
            {nav("settings", "Settings", Settings2)}
            <button className={css.trayButton} onClick={() => call(api.close)}>
              <Minus size={16} /> Hide to tray
            </button>
          </div>
        </aside>
        <main className={css.main}>
          <header className={css.topbar}>
            <div className={css.breadcrumb}>
              <ActionIcon
                className={css.mobileMenu}
                variant="subtle"
                color="gray"
                onClick={() => setMobile(!mobile)}
                aria-label="Menu"
              >
                <Menu />
              </ActionIcon>
              <span>Workspace</span>
              <ChevronRight size={15} />
              <b>
                {current?.name || navigation.find((n) => n.id === page)?.label}
              </b>
            </div>
            <Group gap="sm">
              <Tooltip label="Activity and notifications">
                <Indicator
                  label={unread > 9 ? "9+" : unread}
                  size={17}
                  offset={3}
                  color="red.8"
                  disabled={!unread}
                >
                  <ActionIcon
                    variant="default"
                    size="lg"
                    onClick={() => go("activity")}
                    aria-label={
                      unread ? `Activity, ${unread} unread` : "Activity"
                    }
                  >
                    <Bell size={18} />
                  </ActionIcon>
                </Indicator>
              </Tooltip>
              <Button
                color="lime"
                variant="light"
                leftSection={<RefreshCw size={16} />}
                loading={busy}
                onClick={refresh}
              >
                Refresh
              </Button>
            </Group>
          </header>
          <div className={css.content}>
            {!desktop && (
              <div className={css.demoBanner}>
                <CircleAlert size={16} /> Browser preview: battery data and
                hardware actions are simulated. Run the desktop app for live
                devices.
              </div>
            )}
            <ErrorBoundary key={page}>
              {page === "dashboard" && (
                <OverviewPage
                  config={config}
                  snapshot={snapshot}
                  notices={notices}
                  parts={parts}
                  devices={devices}
                  present={present}
                  pick={pick}
                  go={go}
                />
              )}
              {current && (
                <DevicePage
                  key={current.id}
                  device={current}
                  reading={snapshot[current.id] || emptyReading}
                  last={snapshot[`${current.id}_last`]}
                  config={config}
                  estimate={snapshot[`${current.id}_est`]}
                  save={save}
                  write={write}
                  saveToKeyboard={saveToKeyboard}
                  setStandby={setStandby}
                  call={call}
                  go={go}
                />
              )}
              {page === "lighting" && (
                <LightingPage
                  config={config}
                  save={save}
                  write={write}
                  saveToKeyboard={saveToKeyboard}
                  parts={parts}
                  tab={tab}
                  setTab={setTab}
                  board={snapshot.board || emptyReading}
                  gpu={snapshot.gpu || emptyReading}
                />
              )}
              {page === "profiles" && (
                <ProfilesPage config={config} save={save} pick={pick} />
              )}
              {page === "activity" && (
                <ActivityPage
                  notices={notices}
                  history={history}
                  low={config.low}
                  call={call}
                />
              )}
              {page === "settings" && (
                <SettingsPage
                  config={config}
                  save={save}
                  inventory={inventory}
                  call={call}
                />
              )}
            </ErrorBoundary>
          </div>
        </main>
        {toast && (
          <Alert
            className={css.toast}
            role={toast.error ? "alert" : "status"}
            variant="filled"
            color={toast.error ? "red.9" : "dark.5"}
            icon={
              toast.pending ? (
                <Loader size={16} color="lime" />
              ) : toast.error ? (
                <CircleAlert size={18} />
              ) : toast.title ? (
                <Info size={18} />
              ) : (
                <Check size={18} />
              )
            }
            withCloseButton
            closeButtonLabel="Dismiss"
            onClose={() => setToast(null)}
          >
            {toast.text}
            {toast.undo && (
              <Button
                variant="white"
                color="dark.9"
                size="compact-xs"
                ml="sm"
                onClick={() => {
                  setToast(null);
                  toast.undo(config, save);
                }}
              >
                Undo
              </Button>
            )}
          </Alert>
        )}
        <Modal
          opened={!!confirm}
          onClose={cancel}
          title={confirm?.title}
          centered
          size="md"
        >
          <Stack>
            <p className={css.modalText}>{confirm?.body}</p>
            <Group justify="flex-end">
              <Button variant="default" onClick={cancel}>
                Cancel
              </Button>
              <Button
                color="lime"
                onClick={() => {
                  const a = confirm?.action;
                  setConfirm(null);
                  a?.();
                }}
              >
                Confirm
              </Button>
            </Group>
          </Stack>
        </Modal>
      </div>
    </div>
  );
}
