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
  CircleAlert,
  Info,
  Download,
  Fan,
  Layers,
  LayoutGrid,
  Lightbulb,
  LightbulbOff,
  Menu,
  Minus,
  Palette,
  RefreshCw,
  Settings2,
} from "lucide-react";
import { version } from "../package.json";
import { api, desktop } from "./api";
import LightsOff from "./components/LightsOff";
import Logo from "./components/Logo";
import Banner from "./components/Banner";
import WindowButtons from "./components/WindowButtons";
import { defaultConfig, describe, emptyReading, ownLights } from "./devices";
import ErrorBoundary from "./ErrorBoundary";
import { glow, profileOf } from "./lighting";
import ActivityPage from "./pages/Activity/ActivityPage";
import DevicePage from "./pages/Device/DevicePage";
import FansPage from "./pages/Fans/FansPage";
import LightingPage from "./pages/Lighting/LightingPage";
import OverviewPage from "./pages/Overview/OverviewPage";
import ProfilesPage from "./pages/Profiles/ProfilesPage";
import SettingsPage from "./pages/Settings/SettingsPage";
import { isAlert } from "./readings";
import { same, toList, toMap } from "./sent";
import { latestVersion, newer } from "./updates";
import useDraft from "./useDraft";
import css from "./App.module.css";

const pages = [
  { id: "dashboard", name: "Overview", icon: LayoutGrid },
  { id: "lighting", name: "Lighting", icon: Palette },
  { id: "profiles", name: "Profiles", icon: Layers },
  { id: "activity", name: "Activity", icon: Activity },
];
const fansPage = { id: "fans", name: "Fans", icon: Fan };
const settings = { id: "settings", name: "Settings", icon: Settings2 };
// The hardware found on this PC so far, as { mouse: { brand, name, … } }.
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
    [found, setFound] = useState(storedParts),
    // The first reading of the graphics cards' fans.
    [fans, setFans] = useState(null),
    // The memory, if the app knows lights of its maker.
    [memory, setMemory] = useState(null),
    [latest, setLatest] = useState(null),
    // Counts up when the headset has answered. Its page then stops showing what was asked for.
    [answers, setAnswers] = useState(0);
  // How many of the headset's answers are still to come.
  const waiting = useRef(0);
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
  useEffect(() => {
    pull();
    const stop = api.subscribe(pull, (r) => {
      // An Undo offer stays, and so does an error when others went well. All are in Activity too.
      setToast((t) => (t?.undo || (t?.error && !r.error) ? t : r));
      if (r.title !== "Headset settings") return;
      waiting.current -= 1;
      if (waiting.current <= 0) pull().then(() => setAnswers((n) => n + 1));
    });
    return stop;
  }, [pull]);
  useEffect(() => {
    if (page === "activity") api.history().then(setHistory).catch(fail);
  }, [
    page,
    state.snapshot.message,
    state.snapshot.mouse?.updated,
    state.snapshot.headset?.updated,
  ]);
  useEffect(() => {
    api.fans().then(setFans, () => {}); // Without an answer there's no Fans page.
    api.memory().then(setMemory, () => {});
  }, []);
  const ask = state.config.check_updates;
  useEffect(() => {
    if (ask) latestVersion().then(setLatest);
  }, [ask]);
  // `success` is the text to show, or { text, undo }. Nothing is shown if `fn` returns false.
  const call = async (fn, success) => {
    clearError();
    try {
      const done = await fn();
      await pull();
      if (success && done !== false)
        setToast(success.text ? success : { text: success });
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
  const send = (fn, pending) =>
    call(() => {
      setToast({ text: pending, pending: true });
      return fn();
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
  // `change` gets the settings as they are by now and returns what to replace.
  const persist = async (change, confirmed) => {
    const now = unsaved.current ?? state.config;
    const next = { ...now, ...change(now) };
    unsaved.current = next;
    saving.current += 1;
    try {
      await api.save(next, confirmed);
      await pull();
    } finally {
      saving.current -= 1;
      if (!saving.current) unsaved.current = null;
    }
  };
  const save = (config, success = "Settings saved") => {
    const switching = config.profile !== state.config.profile;
    const headset = config.headset_queries && !state.config.headset_queries;
    const keyboard = config.keyboard_rgb && !state.config.keyboard_rgb;
    // A profile that syncs the mouse was allowed to when it was made.
    const sync = config.sync_mouse && !state.config.sync_mouse && !switching;
    const board = config.board_rgb && !state.config.board_rgb;
    const gpu = config.gpu_rgb && !state.config.gpu_rgb;
    const others = config.devices_rgb && !state.config.devices_rgb;
    const need = headset || keyboard || sync || board || gpu || others;
    const doSave = () =>
      call(
        () =>
          persist(
            () => ({
              ...Object.fromEntries(
                Object.entries(config).filter(
                  ([k, v]) => !same(v, state.config[k]),
                ),
              ),
              ...(switching && profileOf(config)),
            }),
            need,
          ),
        success,
      );
    if (need)
      setConfirm({
        title: "Enable experimental hardware control?",
        body: [
          (headset || keyboard || sync || others) &&
            "Close the manufacturer software first.",
          keyboard &&
            "The app then sends your keyboard color live while it runs.",
          headset &&
            "Active headset queries can interrupt audio. If that happens, turn them off and replug the receiver.",
          sync &&
            "Sync writes the closest match to the mouse's memory now and each time keyboard lighting changes.",
          board &&
            "The app then controls your motherboard's lights while it runs. Close SignalRGB and OpenRGB, and don't use the lighting page of the board maker's own app.",
          gpu &&
            `The app also controls your graphics card's light while it runs. ${
              parts.gpu?.effects?.length
                ? "The card keeps each new look in its own memory, so the app only sends one when you change it."
                : "It only changes the color and saves nothing to the card."
            }`,
          others &&
            "The app then sends colors live to your other devices. It saves nothing on them. Support for most models is new, so if one misbehaves, turn this off and replug it.",
        ]
          .filter(Boolean)
          .join(" "),
        action: doSave,
      });
    else doSave();
  };
  const light = useDraft(state.config, save);
  // Saves mouse settings, which also sends them. `all` sends the unchanged ones too.
  // Asks before the first write only.
  const write = (values, all) => {
    const run = () =>
      send(async () => {
        await persist(
          (now) => ({ mouse: toList({ ...toMap(now.mouse), ...values }) }),
          true,
        );
        if (all) await api.mouseResend();
      }, "Sending to the mouse…");
    if (localStorage.getItem("mouseWrites")) return run();
    setConfirm({
      title: "Write settings to the mouse?",
      body: "They're saved in the mouse's memory and stay after a restart. Each profile remembers its own, so switching profiles writes them too. If the mouse is asleep, the app sends them when it wakes up. The mouse can't confirm them, so check that they took effect. You won't be asked again.",
      action: () => {
        localStorage.setItem("mouseWrites", "ok");
        run();
      },
    });
  };
  const restore = (settings) =>
    setConfirm({
      title: "Restore this backup?",
      body: `This replaces your settings and profiles with the ${settings.profiles?.length ?? 0} in the file, and turns on the lights and mouse settings saved in it.`,
      action: () =>
        call(() => persist(() => settings, true), "Backup restored"),
    });
  // Asks before the first one only.
  // `changes` lists each setting with its value.
  const setHeadset = (changes) => {
    const run = () =>
      send(async () => {
        waiting.current = changes.length;
        for (const [setting, value] of changes)
          await api.headsetSet(setting, value);
      }, "Sending to the headset…");
    if (localStorage.getItem("headsetWrites")) return run();
    setConfirm({
      title: "Change settings on the headset?",
      body: "The headset has to be on, and keeps what you set. Its sound may cut out for a moment. Support for most models is new and most can't confirm a change, so check that it took effect. You won't be asked again.",
      action: () => {
        localStorage.setItem("headsetWrites", "ok");
        run();
      },
    });
  };
  // `done` gets what is set then, or null if it wasn't taken.
  const tune = (keyboard, change, done) => {
    const what = keyboard ? "keyboard" : "mouse";
    const run = () =>
      call(async () => {
        setToast({ text: `Sending to the ${what}…`, pending: true });
        try {
          done(await api.tune(keyboard, change));
        } catch (e) {
          done(null);
          throw e;
        }
      }, "Settings sent");
    if (localStorage.getItem("tuneWrites")) return run();
    setConfirm({
      title: `Change settings on the ${what}?`,
      body: `The ${what} keeps what you set, also on other PCs. Support for most models is new, so check that it took effect. You won't be asked again.`,
      action: () => {
        localStorage.setItem("tuneWrites", "ok");
        run();
      },
    });
  };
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
  const lights = ownLights(parts);
  const devices = [parts.mouse, parts.headset, parts.keyboard].filter(Boolean);
  const shown = fans?.cards.length ? [...pages, fansPage] : pages;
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
    save(
      { ...config, profile: p.name, ...profileOf(p) },
      `${p.name} profile on`,
    );
  // Results of your own commands ("info") were already shown when they happened.
  const unread = notices.filter((n) => isAlert(n) && n.time > seen).length;
  const newest = notices[0]?.time || 0;
  useEffect(() => {
    if (page !== "activity" || newest <= seen) return;
    localStorage.setItem("seen", newest);
    setSeen(newest);
  }, [page, newest, seen]);
  const setDark = (lights_off) =>
    save({ ...config, lights_off }, lights_off ? "" : "Lights on");
  const update = ask && latest && newer(latest, version) ? latest : null;
  const nav = ({ id, name, brand, icon: Icon }) => (
    <button
      key={id}
      className={css.navItem}
      aria-current={page === id ? "page" : undefined}
      aria-label={brand && `${brand} ${name}`}
      onClick={() => go(id)}
    >
      <Icon size={18} />
      <span>{name}</span>
    </button>
  );
  const dark = config.lights_off || !config.rgb_enabled;
  return (
    <div
      className={css.app}
      style={{ "--light": dark ? "#4a4a48" : glow("#" + config.color) }}
    >
      <div className={css.shell}>
        {mobile && (
          <button
            className={css.overlay}
            aria-label="Close navigation"
            onClick={() => setMobile(false)}
          />
        )}
        <aside className={`${css.sidebar} ${mobile ? css.sidebarOpen : ""}`}>
          <div className={css.logo} data-tauri-drag-region>
            <Logo />
            <strong>Peripheral Hub</strong>
          </div>
          <div className={css.navGroup}>{shown.map(nav)}</div>
          {devices.length > 0 && (
            <div className={css.navGroup}>
              <div className={css.navLabel}>Devices</div>
              {devices.map(nav)}
            </div>
          )}
          <div className={css.sideBottom}>
            {update && (
              <Button
                fullWidth
                mb="xs"
                leftSection={<Download size={16} />}
                onClick={() => call(() => api.open("download"))}
              >
                Get version {update}
              </Button>
            )}
            {nav(settings)}
            <button className={css.navItem} onClick={() => call(api.close)}>
              <Minus size={18} />
              <span>Hide to tray</span>
            </button>
          </div>
        </aside>
        <main className={css.main}>
          {desktop && <WindowButtons />}
          <header
            className={css.topbar}
            data-desktop={desktop || undefined}
            data-tauri-drag-region
          >
            <ActionIcon
              className={css.mobileMenu}
              onClick={() => setMobile(!mobile)}
              aria-label="Menu"
            >
              <Menu size={18} />
            </ActionIcon>
            <h1 data-tauri-drag-region>
              {
                [...shown, settings, ...devices].find((p) => p.id === page)
                  ?.name
              }
            </h1>
            <Group gap="xs" wrap="nowrap">
              <Button
                variant="default"
                leftSection={
                  config.lights_off ? (
                    <Lightbulb size={16} />
                  ) : (
                    <LightbulbOff size={16} />
                  )
                }
                onClick={() => setDark(!config.lights_off)}
              >
                {config.lights_off ? "Turn lights on" : "All lights off"}
              </Button>
              <Tooltip label="Activity and notifications">
                <Indicator
                  label={unread > 9 ? "9+" : unread}
                  size={16}
                  offset={4}
                  color="red.8"
                  disabled={!unread}
                >
                  <ActionIcon
                    variant="default"
                    onClick={() => go("activity")}
                    aria-label={
                      unread ? `Activity, ${unread} unread` : "Activity"
                    }
                  >
                    <Bell size={16} />
                  </ActionIcon>
                </Indicator>
              </Tooltip>
              <Button
                variant="default"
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
              <Banner icon={CircleAlert}>
                Browser preview: battery data and hardware actions are
                simulated. Run the desktop app for live devices.
              </Banner>
            )}
            {config.lights_off && (
              <LightsOff config={config} parts={lights} snapshot={snapshot} />
            )}
            <ErrorBoundary key={page}>
              {page === "dashboard" && (
                <OverviewPage
                  config={config}
                  snapshot={snapshot}
                  notices={notices}
                  parts={parts}
                  devices={devices}
                  pick={pick}
                  go={go}
                  call={call}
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
                  setHeadset={setHeadset}
                  tune={tune}
                  answers={answers}
                  light={light}
                  call={call}
                />
              )}
              {page === "lighting" && (
                <LightingPage
                  light={light}
                  config={config}
                  save={save}
                  write={write}
                  saveToKeyboard={saveToKeyboard}
                  parts={lights}
                  tab={tab}
                  setTab={setTab}
                  snapshot={snapshot}
                  call={call}
                  memory={memory}
                  persist={persist}
                  ask={setConfirm}
                />
              )}
              {page === "fans" && (
                <FansPage
                  first={fans}
                  fans={config.fans}
                  persist={persist}
                  call={call}
                  ask={setConfirm}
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
                  call={call}
                  restore={restore}
                  update={update}
                  latest={latest}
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
                <Loader size={16} />
              ) : toast.error ? (
                <CircleAlert size={16} />
              ) : toast.title ? (
                <Info size={16} />
              ) : (
                <Check size={16} />
              )
            }
            withCloseButton
            closeButtonLabel="Dismiss"
            onClose={() => setToast(null)}
          >
            {toast.text}
            {toast.undo && (
              <Button
                size="compact-sm"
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
          onClose={() => setConfirm(null)}
          title={confirm?.title}
          centered
          size="md"
        >
          <Stack>
            <p className={css.modalText}>{confirm?.body}</p>
            <Group justify="flex-end" gap="xs">
              <Button variant="default" onClick={() => setConfirm(null)}>
                Cancel
              </Button>
              <Button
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
