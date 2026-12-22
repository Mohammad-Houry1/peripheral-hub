import React, { useCallback, useEffect, useRef, useState } from "react";
import {
  ActionIcon,
  Alert,
  Badge,
  Button,
  ColorInput,
  ColorPicker,
  Group,
  Indicator,
  Modal,
  NumberInput,
  Progress,
  Select,
  Slider,
  Stack,
  Switch,
  Table,
  Tabs,
  TextInput,
  Tooltip,
} from "@mantine/core";
import {
  Activity,
  ArrowLeft,
  ArrowRight,
  ArrowUpRight,
  Battery,
  BatteryCharging,
  Bell,
  Check,
  ChevronRight,
  CircleAlert,
  CircuitBoard,
  Command,
  Copy,
  ExternalLink,
  Info,
  Keyboard,
  Layers,
  LayoutGrid,
  Menu,
  Microchip,
  Minus,
  Mouse,
  Palette,
  Plus,
  Power,
  RefreshCw,
  Settings2,
  Square,
  Trash2,
  Usb,
  Wifi,
  X,
  Zap,
} from "lucide-react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api, desktop } from "./api";
import {
  boardZones,
  devices,
  emptyReading,
  defaultConfig,
  keyboardRows,
} from "./devices";
import BatteryChart from "./BatteryChart";
import css from "./App.module.css";
const navigation = [
  { id: "dashboard", label: "Overview", icon: LayoutGrid },
  { id: "lighting", label: "Lighting", icon: Palette },
  { id: "profiles", label: "Profiles", icon: Layers },
  { id: "activity", label: "Activity", icon: Activity },
  { id: "settings", label: "Settings", icon: Settings2 },
];
const clock = (t) =>
  t
    ? new Date(t * 1000).toLocaleTimeString([], {
        hour: "2-digit",
        minute: "2-digit",
      })
    : "—";
const time = (t) =>
  t
    ? new Date(t * 1000).toLocaleString([], {
        month: "short",
        day: "numeric",
        hour: "2-digit",
        minute: "2-digit",
      })
    : "—";
const batteryColor = (p, c) =>
  p == null ? "gray" : p <= c.critical ? "red" : p <= c.low ? "yellow" : "lime";
const infoStatus = (r, device) =>
  !r.present
    ? "Not detected"
    : r.status?.toLowerCase().includes("paused") ||
        r.status?.toLowerCase().includes("running")
      ? "Paused"
      : device.battery && r.percent == null
        ? "Awaiting data"
        : "Connected";
// The devices can't report most settings, so remember the last ones sent from this PC.
const lastSent = () => JSON.parse(localStorage.getItem("sent") || "{}");
const remember = (action) =>
  localStorage.setItem("sent", JSON.stringify({ ...lastSent(), ...action }));
function Status({ r, device }) {
  const s = infoStatus(r, device);
  return (
    <span className={css.status} data-state={s}>
      <i />
      {s}
    </span>
  );
}
function SectionTitle({ title, description, action }) {
  return (
    <div className={css.sectionHeader}>
      <div>
        <h2>{title}</h2>
        {description && <p>{description}</p>}
      </div>
      {action}
    </div>
  );
}
function Panel({ children, className = "" }) {
  return <section className={`${css.panel} ${className}`}>{children}</section>;
}
function Hint({ children }) {
  return (
    <Tooltip label={children} multiline w={280} withArrow>
      <span className={css.hint} tabIndex={0} aria-label={children}>
        <Info size={14} />
      </span>
    </Tooltip>
  );
}
const hinted = (label, hint) => (
  <span className={css.hintLabel}>
    {label} <Hint>{hint}</Hint>
  </span>
);
// Measured from discharge history once there is enough of it, otherwise from the maker's rating.
const timeLeft = (d, r, est, long) => {
  if (est != null) return `About ${est.toFixed(1)} h left`;
  if (!d.ratedHours || r.percent == null || r.cable !== false) return null;
  const h = Math.round((r.percent * d.ratedHours) / 100);
  return long
    ? `About ${h} h left, based on the ${d.ratedHours} h rating. A measured estimate replaces it after about an hour of use and a 5% drop.`
    : `About ${h} h left (rated)`;
};
function App() {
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
    [busy, setBusy] = useState(false),
    [error, setError] = useState(""),
    [feedback, setFeedback] = useState(""),
    [result, setResult] = useState(null),
    [seen, setSeen] = useState(() => +localStorage.getItem("seen") || 0),
    [confirm, setConfirm] = useState(null),
    [mobile, setMobile] = useState(false),
    [history, setHistory] = useState([]),
    [inventory, setInventory] = useState([]);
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
      setError(String(e));
    }
  }, []);
  useEffect(() => {
    pull();
    const stop = api.subscribe(pull, setResult);
    return stop;
  }, [pull]);
  useEffect(() => {
    if (page === "activity")
      api
        .history()
        .then(setHistory)
        .catch((e) => setError(String(e)));
    if (page === "settings")
      api
        .inventory()
        .then(setInventory)
        .catch((e) => setError(String(e)));
  }, [
    page,
    state.snapshot.message,
    state.snapshot.mouse?.updated,
    state.snapshot.headset?.updated,
  ]);
  const call = async (fn, success) => {
    setError("");
    setBusy(true);
    try {
      await fn();
      await pull();
      if (success) setFeedback(success);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };
  useEffect(() => {
    if (!result) return;
    const id = setTimeout(() => setResult(null), 8000);
    return () => clearTimeout(id);
  }, [result]);
  // Hardware commands answer later, through a "hub-result" event that replaces `pending`.
  const send = (fn, pending) =>
    call(async () => {
      setFeedback("");
      setResult({ text: pending });
      try {
        await fn();
      } catch (e) {
        setResult(null);
        throw e;
      }
    });
  const go = (p) => {
    setPage(p);
    setMobile(false);
    setFeedback("");
    setResult(null);
    setError("");
  };
  const save = (config, success = "Settings saved") => {
    const headset = config.headset_queries && !state.config.headset_queries;
    const keyboard = config.keyboard_rgb && !state.config.keyboard_rgb;
    const sync = config.sync_mouse && !state.config.sync_mouse;
    const board = config.board_rgb && !state.config.board_rgb;
    const gpu = config.gpu_rgb && !state.config.gpu_rgb;
    const need = headset || keyboard || sync || board || gpu;
    const doSave = () => call(() => api.save(config, need), success);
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
  const write = (action) =>
    setConfirm({
      title: "Apply mouse settings?",
      body: action.Lighting
        ? "This saves the lighting on the mouse, so it stays after a restart. The app sends it only after the mouse answers a battery query."
        : action.Sleep
          ? "The mouse keeps this setting after a restart. It can't confirm the change, so check that it sleeps when left alone."
          : "The app sends the same bytes Glorious CORE does, checked against a USB recording, and only after the mouse answers a battery query. The mouse keeps the setting after a restart.",
      action: () =>
        send(async () => {
          await api.mouseWrite(action);
          remember(action);
        }, "Sending to the mouse…"),
    });
  const setStandby = (minutes) =>
    setConfirm({
      title: "Change headset auto power-off?",
      body: "The headset must be on. Audio may cut out for a few seconds. The headset keeps the setting and the app reads it back to check.",
      action: () =>
        send(async () => {
          await api.headsetStandby(minutes);
          remember({ Standby: minutes });
        }, "Sending to the headset…"),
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
  const current = devices.find((d) => d.id === page);
  const { config, snapshot, notices } = state;
  const pick = (p) =>
    save({ ...config, profile: p.name, ...lit(p) }, `${p.name} profile on`);
  // Results of your own commands ("info") were already shown when they happened.
  const unread = notices.filter(
    (n) => n.kind !== "info" && n.time > seen,
  ).length;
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
          <div className={css.navGroup}>
            <div className={css.navLabel}>YOUR HARDWARE</div>
            {devices.map((d) => nav(d.id, d.brand + " " + d.name, d.icon))}
          </div>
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
                onClick={() => call(api.refresh, "Refresh requested")}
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
            {error && (
              <Alert
                color="red"
                icon={<CircleAlert size={18} />}
                withCloseButton
                onClose={() => setError("")}
                mb="md"
              >
                {error}
              </Alert>
            )}
            {feedback && (
              <Alert
                color="lime"
                icon={<Check size={18} />}
                withCloseButton
                onClose={() => setFeedback("")}
                mb="md"
              >
                {feedback}
              </Alert>
            )}
            {result && (
              <Alert
                variant="filled"
                color={result.error ? "red.9" : "dark.5"}
                icon={
                  result.error ? <CircleAlert size={18} /> : <Info size={18} />
                }
                withCloseButton
                onClose={() => setResult(null)}
                pos="fixed"
                bottom={24}
                right={24}
                maw={400}
                style={{ zIndex: 150 }}
              >
                {result.text}
              </Alert>
            )}
            {page === "dashboard" && (
              <>
                <div className={css.hero}>
                  <div>
                    <div className={css.eyebrow}>DEVICE CONTROL CENTER</div>
                    <h1>
                      Your setup<span>.</span>
                    </h1>
                    <p>Mouse, headset and keyboard, monitored on this PC.</p>
                  </div>
                  <div className={css.heroMeta}>
                    <div className={css.metric}>
                      <span>DEVICES DETECTED</span>
                      <strong>
                        {present}
                        <small> / 3</small>
                      </strong>
                    </div>
                    <div className={css.metric}>
                      <span>ACTIVE PROFILE</span>
                      <strong className={css.profileValue}>
                        {config.profile}
                      </strong>
                    </div>
                  </div>
                </div>
                <SectionTitle
                  title="Your devices"
                  description="Battery and connection status."
                  action={
                    <span className={css.muted}>
                      <span className={css.liveDot} /> {present} detected
                    </span>
                  }
                />
                <div className={css.deviceGrid}>
                  {devices.map((d) => (
                    <DeviceCard
                      key={d.id}
                      device={d}
                      reading={snapshot[d.id] || emptyReading}
                      estimate={snapshot[`${d.id}_est`]}
                      config={config}
                      onOpen={() => go(d.id)}
                    />
                  ))}
                </div>
                <div className={css.bottomGrid}>
                  <Panel>
                    <SectionTitle
                      title="Quick profiles"
                      action={
                        <button
                          className={css.textButton}
                          onClick={() => go("profiles")}
                        >
                          Manage <ArrowUpRight size={15} />
                        </button>
                      }
                    />
                    <div className={css.profileGrid}>
                      {config.profiles.map((p) => (
                        <ProfileCard
                          key={p.name}
                          profile={p}
                          active={config.profile === p.name}
                          onClick={() => pick(p)}
                        />
                      ))}
                    </div>
                    <div className={css.panelFoot}>
                      <Zap size={15} />
                      {profileShows(config)
                        ? "Click a profile to switch your lighting"
                        : "Nothing follows your profile yet. Turn on live control or sync under Lighting."}
                    </div>
                  </Panel>
                  <Panel>
                    <SectionTitle
                      title="Recent activity"
                      action={
                        <button
                          className={css.textButton}
                          onClick={() => go("activity")}
                        >
                          View all <ArrowUpRight size={15} />
                        </button>
                      }
                    />
                    <NoticeList notices={notices.slice(0, 3)} />
                  </Panel>
                </div>
              </>
            )}
            {current && (
              <DevicePage
                key={current.id}
                device={current}
                reading={snapshot[current.id] || emptyReading}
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
          </div>
        </main>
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
// Replaces the Windows title bar (the window is created without one).
function TitleBar() {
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
function DeviceCard({ device: d, reading: r, estimate, config, onOpen }) {
  const Icon = d.icon;
  return (
    <article className={css.deviceCard}>
      <div className={css.deviceTop}>
        <div className={css.deviceIcon} style={{ color: d.accent }}>
          <Icon size={22} />
        </div>
        <Status r={r} device={d} />
      </div>
      <div className={css.productImage} data-device={d.id}>
        <img src={d.image} alt={`${d.brand} ${d.name}`} />
      </div>
      <div className={css.deviceInfo}>
        <span className={css.brand}>{d.brand}</span>
        <h3>{d.name}</h3>
        <div className={css.connection}>
          {d.battery ? <Wifi size={14} /> : <Usb size={14} />} {d.connection}
        </div>
      </div>
      <div className={css.batteryBlock}>
        {d.battery ? (
          <>
            <div className={css.batteryTitle}>
              <span>
                {r.cable ? (
                  <BatteryCharging size={17} />
                ) : (
                  <Battery size={17} />
                )}{" "}
                Battery
              </span>
              <strong>{r.percent == null ? "—" : `${r.percent}%`}</strong>
            </div>
            <Progress
              color={batteryColor(r.percent, config)}
              value={r.percent ?? 0}
              size={6}
              radius="xl"
            />
            <div className={css.batteryNote}>
              {r.percent == null
                ? r.status || "Waiting for telemetry"
                : (timeLeft(d, r, estimate) ??
                  (r.cable
                    ? "Cable connected"
                    : "Last read " + clock(r.updated)))}
            </div>
          </>
        ) : (
          <>
            <div className={css.batteryTitle}>
              <span>
                <Usb size={17} /> Power
              </span>
              <strong className={css.wired}>Wired</strong>
            </div>
            <div className={css.wireBar} />
            <div className={css.batteryNote}>
              {r.status || "No battery required"}
            </div>
          </>
        )}
      </div>
      <button className={css.deviceButton} onClick={onOpen}>
        Device settings <ArrowRight size={18} />
      </button>
    </article>
  );
}
// Whether anything shows the active profile's lighting.
const profileShows = (c) =>
  c.keyboard_rgb ||
  c.sync_mouse ||
  (c.board_rgb && c.zones.some((z) => z.sync)) ||
  (c.gpu_rgb && c.gpu.sync);
// The lighting fields a profile stores.
const lit = ({
  color,
  brightness,
  rgb_enabled,
  kb_effect,
  kb_speed,
  keys,
}) => ({
  color,
  brightness,
  rgb_enabled,
  kb_effect,
  kb_speed,
  keys,
});
function ProfileCard({ profile: p, active, onClick }) {
  return (
    <button
      className={`${css.profileCard} ${active ? css.profileSelected : ""}`}
      onClick={onClick}
    >
      <i
        className={css.swatch}
        style={{ background: "#" + p.color, opacity: p.rgb_enabled ? 1 : 0.25 }}
      />
      <span>
        <strong>{p.name}</strong>
        <small>
          {p.rgb_enabled
            ? `${effectName(p.kb_effect)} · ${p.brightness}%`
            : "LEDs off"}
        </small>
      </span>
      {active && <Check size={16} color="#b9f77f" />}
    </button>
  );
}
const noticeIcons = { battery: Battery, device: Usb, warning: CircleAlert };
function NoticeIcon({ kind }) {
  const Icon = noticeIcons[kind] || Bell;
  return (
    <div className={css.noticeIcon} data-kind={kind}>
      <Icon size={16} />
    </div>
  );
}
function NoticeList({ notices }) {
  return notices.length ? (
    <div className={css.noticeList}>
      {notices.map((n, i) => (
        <div className={css.notice} key={`${n.time}-${i}`}>
          <NoticeIcon kind={n.kind} />
          <div>
            <strong>{n.title}</strong>
            <p>{n.body}</p>
            <small>{time(n.time)}</small>
          </div>
        </div>
      ))}
    </div>
  ) : (
    <div className={css.empty}>
      <Bell size={26} />
      <strong>No notifications yet</strong>
      <span>Battery and device events will appear here.</span>
    </div>
  );
}
function PageHeading({ title, description, back }) {
  return (
    <div className={css.pageHeading}>
      {back && (
        <button className={css.back} onClick={back}>
          <ArrowLeft size={16} /> All devices
        </button>
      )}
      <h1>
        {title}
        <span>.</span>
      </h1>
      <p>{description}</p>
    </div>
  );
}
function DevicePage({
  device: d,
  reading: r,
  config,
  estimate,
  save,
  write,
  saveToKeyboard,
  setStandby,
  call,
  go,
}) {
  return (
    <>
      <PageHeading
        title={`${d.brand} ${d.name}`}
        description={d.connection}
        back={() => go("dashboard")}
      />
      <div className={css.detailGrid}>
        <Panel className={css.detailHero}>
          <div className={css.detailStatus}>
            <Status r={r} device={d} />
            <Badge variant="outline" color="gray">
              {d.brand}
            </Badge>
          </div>
          <div className={css.detailImage}>
            <img src={d.image} alt={d.name} />
          </div>
          <h2>{d.name}</h2>
          <p className={css.muted}>{r.status || "Awaiting hardware"}</p>
          {d.battery && (
            <>
              <div className={css.batteryTitle}>
                <span>Battery level</span>
                <strong>{r.percent == null ? "—" : `${r.percent}%`}</strong>
              </div>
              <Progress
                value={r.percent ?? 0}
                color={batteryColor(r.percent, config)}
                size="lg"
              />
              <p className={css.muted}>
                {timeLeft(d, r, estimate, true) ??
                  "Time left appears after about an hour of wireless use and a 5% drop."}
              </p>
            </>
          )}
          <div className={css.detailMeta}>
            <span>Connection</span>
            <b>{d.connection}</b>
            <span>Last reading</span>
            <b>{time(r.updated)}</b>
          </div>
        </Panel>
        <Stack gap="lg">
          {d.id === "mouse" && <MouseControls write={write} />}
          {d.id === "keyboard" && (
            <KeyboardControls
              config={config}
              save={save}
              saveToKeyboard={saveToKeyboard}
            />
          )}
          {d.id === "headset" && (
            <Panel>
              <SectionTitle
                title="Headset"
                description="Battery only. Volume, mic and EQ stay in Windows."
              />
              <Alert color="yellow" icon={<CircleAlert size={18} />}>
                By default the app waits for the receiver to report battery.
                Active queries are experimental and can interrupt audio.
              </Alert>
              <div className={css.settingRow}>
                <div>
                  <strong>
                    {hinted(
                      "Experimental active queries",
                      "The app asks the receiver for battery every 3 minutes. Turned off, readings only arrive when the level changes, roughly every 30 minutes.",
                    )}
                  </strong>
                  <p>Ask the receiver for battery every 3 minutes.</p>
                </div>
                <Switch
                  aria-label="Experimental active queries"
                  checked={config.headset_queries}
                  onChange={(e) =>
                    save({
                      ...config,
                      headset_queries: e.currentTarget.checked,
                    })
                  }
                />
              </div>
              <Standby onApply={setStandby} />
              <Button
                variant="light"
                color="lime"
                leftSection={<ExternalLink size={16} />}
                onClick={() => call(api.sound)}
              >
                Open Windows sound settings
              </Button>
            </Panel>
          )}
        </Stack>
      </div>
    </>
  );
}
// The DPI stages and colors Glorious CORE showed on the owner's mouse.
const dpiDefaults = [
  { dpi: 400, color: "#ffa40d" },
  { dpi: 600, color: "#ba01ff" },
  { dpi: 800, color: "#26b4ff" },
  { dpi: 1000, color: "#ff2626" },
  { dpi: 1100, color: "#2ef6ca" },
  { dpi: 3200, color: "#18b30a" },
];
function Standby({ onApply }) {
  const [minutes, setMinutes] = useState(() =>
    String(lastSent().Standby ?? 15),
  );
  return (
    <Group align="end" mb="md">
      <Select
        label={hinted(
          "Turn off when idle",
          "The headset powers itself off after this long without use. Press its power button to turn it back on.",
        )}
        data={[
          ...["5", "15", "30", "45", "60"].map((v) => ({
            value: v,
            label: `${v} minutes`,
          })),
          { value: "0", label: "Never" },
        ]}
        value={minutes}
        onChange={(v) => setMinutes(v || "15")}
        flex={1}
      />
      <Button variant="light" onClick={() => onApply(+minutes)}>
        Apply
      </Button>
    </Group>
  );
}
function MouseControls({ write }) {
  const [sent] = useState(lastSent),
    [stages, setStages] = useState(
      sent.Dpi?.stages.map((dpi, i) => ({
        dpi,
        color: rgbHex(sent.Dpi.colors[i]),
      })) ?? dpiDefaults,
    ),
    [stage, setStage] = useState(String(sent.Dpi?.active ?? 5)),
    [poll, setPoll] = useState(String(sent.Polling ?? 1000)),
    [debounce, setDebounce] = useState(sent.Debounce ?? 0),
    [sleep, setSleep] = useState(String(sent.Sleep ?? 5));
  const edit = (i, part) =>
    setStages((s) => s.map((x, j) => (i === j ? { ...x, ...part } : x)));
  return (
    <Panel>
      <SectionTitle
        title="Performance"
        description="The mouse can't report its current values. These fields start with the last ones you sent from here."
      />
      <div className={css.fieldBlock}>
        <strong>
          {hinted(
            "DPI sensitivity",
            "How far the cursor moves when you move the mouse one inch. The DPI button on the mouse cycles through these stages, and the mouse lights up in the stage's color when you switch.",
          )}
        </strong>
        <div className={css.fourFields}>
          {stages.map((s, i) => (
            <div key={i}>
              <NumberInput
                label={`Stage ${i + 1}`}
                min={100}
                max={19000}
                step={50}
                value={s.dpi}
                onChange={(v) => edit(i, { dpi: v })}
              />
              <ColorInput
                mt={6}
                aria-label={`Stage ${i + 1} color`}
                format="hex"
                value={s.color}
                onChange={(v) => edit(i, { color: v })}
                swatches={swatches}
              />
            </div>
          ))}
        </div>
        <Group gap="xs">
          <Button
            variant="subtle"
            size="xs"
            disabled={stages.length >= 6}
            onClick={() => setStages((s) => [...s, dpiDefaults[s.length]])}
          >
            Add stage
          </Button>
          <Button
            variant="subtle"
            size="xs"
            disabled={stages.length <= 1}
            onClick={() => {
              setStages((s) => s.slice(0, -1));
              setStage((a) => String(Math.min(+a, stages.length - 1)));
            }}
          >
            Remove last stage
          </Button>
        </Group>
        <Group justify="space-between" align="end">
          <Select
            label={hinted(
              "Active stage",
              "The stage the mouse switches to when you apply.",
            )}
            value={stage}
            onChange={(v) => setStage(v || "1")}
            data={stages.map((_, i) => String(i + 1))}
            w={130}
          />
          <Button
            disabled={stages.some(
              (s) =>
                typeof s.dpi !== "number" ||
                s.dpi < 100 ||
                s.dpi > 19000 ||
                !/^#[\da-f]{6}$/i.test(s.color),
            )}
            onClick={() =>
              write({
                Dpi: {
                  stages: stages.map((s) => s.dpi),
                  colors: stages.map((s) => hexRgb(s.color)),
                  active: +stage,
                },
              })
            }
          >
            Apply DPI
          </Button>
        </Group>
      </div>
      <div className={css.fieldBlock}>
        <Group align="end">
          <Select
            label={hinted(
              "Polling rate",
              "How many times per second the mouse reports to the PC. 1000 Hz feels smoothest. Lower rates use a little less battery.",
            )}
            data={["125", "250", "500", "1000"].map((v) => ({
              value: v,
              label: `${v} Hz`,
            }))}
            value={poll}
            onChange={(v) => setPoll(v || "1000")}
            flex={1}
          />
          <Button variant="light" onClick={() => write({ Polling: +poll })}>
            Apply
          </Button>
        </Group>
        <Group align="end">
          <NumberInput
            label={hinted(
              "Debounce (ms)",
              "How long a button ignores extra contact after a click. Raise it if one click sometimes counts as two.",
            )}
            value={debounce}
            onChange={setDebounce}
            min={0}
            max={32}
            flex={1}
          />
          <Button
            variant="light"
            disabled={
              typeof debounce !== "number" || debounce < 0 || debounce > 32
            }
            onClick={() => write({ Debounce: debounce })}
          >
            Apply
          </Button>
        </Group>
        <Group align="end">
          <Select
            label={hinted(
              "Sleep when idle",
              "The mouse goes to sleep after this long without use, lights included. Move it or click to wake it.",
            )}
            data={["1", "3", "5", "10", "15", "30"].map((v) => ({
              value: v,
              label: v === "1" ? "1 minute" : `${v} minutes`,
            }))}
            value={sleep}
            onChange={(v) => setSleep(v || "5")}
            flex={1}
          />
          <Button variant="light" onClick={() => write({ Sleep: +sleep })}>
            Apply
          </Button>
        </Group>
      </div>
    </Panel>
  );
}
// The effect, color, speed and brightness that the keyboard and every synced part show.
const sharedLook = (c) => ({
  effect: c.kb_effect,
  color: c.color,
  speed: c.kb_speed,
  brightness: c.brightness,
});
const withShared = (config, { effect, speed, ...part }) => ({
  ...config,
  ...part,
  ...(effect && { kb_effect: effect }),
  ...(speed != null && { kb_speed: speed }),
  rgb_enabled: true,
});
// Applies each change at once; sliders and color drags apply on release.
// `source` is the config the look comes from: a new one resets the controls.
function LookControls({
  look,
  source,
  effects,
  colorLabel = "Color",
  onChange,
}) {
  const [draft, setDraft] = useState(look);
  const raw = useRef("");
  useEffect(() => setDraft(look), [source]);
  const preview = (part) => setDraft((d) => ({ ...d, ...part }));
  const apply = (part) => {
    preview(part);
    onChange(part);
  };
  const color = {
    format: "hex",
    value: "#" + draft.color,
    swatches,
    onChange: (v) => {
      raw.current = v;
      preview({ color: v.replace("#", "") });
    },
    // Typing "#ff0000" passes through the valid "#ff0", so wait for all six digits.
    onChangeEnd: () =>
      /^#[\da-f]{6}$/i.test(raw.current) &&
      apply({ color: raw.current.slice(1).toUpperCase() }),
  };
  const slider = (key, label) => (
    <>
      <div className={css.sliderLabel}>
        <b>{label}</b>
        <span>{draft[key]}%</span>
      </div>
      <Slider
        value={draft[key]}
        onChange={(v) => preview({ [key]: v })}
        onChangeEnd={(v) => apply({ [key]: v })}
        color="lime"
        thumbLabel={label}
      />
    </>
  );
  const off = draft.effect === "off";
  return (
    <>
      {!off && effect(draft.effect).color && (
        <div className={css.colorRow}>
          <ColorInput {...color} label={colorLabel} />
          <ColorPicker {...color} withPicker={false} swatchesPerRow={10} />
        </div>
      )}
      <Select
        mt="md"
        label="Effect"
        description={
          effects === kbEffectGroups ? effect(draft.effect).hint : undefined
        }
        data={effects}
        value={draft.effect}
        allowDeselect={false}
        onChange={(v) => apply({ effect: v })}
      />
      {!off &&
        !["static", "perkey"].includes(draft.effect) &&
        slider("speed", "Speed")}
      {!off && slider("brightness", "Brightness")}
    </>
  );
}
function KeyboardControls({ config, save, saveToKeyboard }) {
  // Changing the lighting here also turns live control on, so the keys show it.
  const change = (part) =>
    save({ ...withShared(config, part), keyboard_rgb: true }, "");
  return (
    <Panel>
      <SectionTitle
        title="Keyboard lighting"
        description="Changes show on the keyboard right away. Save them to the keyboard to keep them when the app is closed."
      />
      <LookControls
        look={sharedLook(config)}
        source={config}
        effects={kbEffectGroups}
        colorLabel={config.kb_effect === "perkey" ? "Base color" : "Color"}
        onChange={change}
      />
      <div className={css.settingRow}>
        <div>
          <strong>
            {hinted(
              "Live control",
              "While the app runs, it sends your lighting to the keyboard about 20 times a second. With this off, the keyboard shows its saved profile.",
            )}
          </strong>
          <p>Close NGENUITY or OpenRGB first.</p>
        </div>
        <Switch
          aria-label="Live control"
          checked={config.keyboard_rgb}
          onChange={(e) =>
            save({ ...config, keyboard_rgb: e.currentTarget.checked }, "")
          }
        />
      </div>
      <div className={css.settingRow}>
        <div>
          <strong>LEDs on</strong>
          <p>Turn off to blank the keys and every synced part.</p>
        </div>
        <Switch
          aria-label="LEDs on"
          checked={config.rgb_enabled}
          onChange={(e) =>
            save({ ...config, rgb_enabled: e.currentTarget.checked }, "")
          }
        />
      </div>
      <OnboardSave config={config} saveToKeyboard={saveToKeyboard} />
    </Panel>
  );
}
function OnboardSave({ config, saveToKeyboard }) {
  const [profile, setProfile] = useState("1"),
    [game, setGame] = useState(false),
    [altTab, setAltTab] = useState(false);
  const keyPress = ["fade", "explosion", "flame"].includes(config.kb_effect);
  return (
    <div className={css.subsection}>
      <h3>Save to keyboard</h3>
      <p className={css.subsectionText}>
        Stores the applied lighting in one of the keyboard's 3 profiles. The
        keyboard plays it whenever live control is off or the app is closed.
      </p>
      <div className={css.settingRow}>
        <div>
          <strong>
            {hinted(
              "Game mode",
              "Blocks keys that can pull you out of a game while this profile is active.",
            )}
          </strong>
          <p>Saved with the profile.</p>
        </div>
        <Switch
          aria-label="Game mode"
          checked={game}
          onChange={(e) => setGame(e.currentTarget.checked)}
        />
      </div>
      <div className={css.settingRow}>
        <div>
          <strong>Block Alt+Tab</strong>
          <p>Only while game mode is on.</p>
        </div>
        <Switch
          aria-label="Block Alt+Tab"
          disabled={!game}
          checked={game && altTab}
          onChange={(e) => setAltTab(e.currentTarget.checked)}
        />
      </div>
      <div className={css.saveRow}>
        <Select
          label="Keyboard profile"
          data={["1", "2", "3"]}
          value={profile}
          allowDeselect={false}
          onChange={(v) => setProfile(v || "1")}
          w={150}
        />
        <Button
          color="lime"
          disabled={keyPress}
          onClick={() => saveToKeyboard(+profile, game, game && altTab)}
        >
          Save to profile {profile}
        </Button>
      </div>
      {keyPress && (
        <p className={css.note}>
          Key-press effects run in the app, so they can't be saved.
        </p>
      )}
    </div>
  );
}
// Effects the app animates itself; the keyboard only ever receives plain frames.
// color: the effect uses the main color.
const kbEffectGroups = [
  {
    group: "Steady",
    items: [
      {
        value: "static",
        label: "Static",
        color: true,
        hint: "One color on every key.",
      },
      {
        value: "perkey",
        label: "Per-key",
        color: true,
        hint: "Your base color, plus keys you paint one by one.",
      },
    ],
  },
  {
    group: "Animated",
    items: [
      {
        value: "breathing",
        label: "Breathing",
        color: true,
        hint: "Your color fades in and out.",
      },
      {
        value: "spectrum",
        label: "Spectrum cycle",
        hint: "The whole keyboard fades through every color.",
      },
      {
        value: "wave",
        label: "Rainbow wave",
        hint: "Rainbow colors roll across the keys from left to right.",
      },
      {
        value: "confetti",
        label: "Confetti",
        hint: "Random keys flash random colors.",
      },
      {
        value: "swipe",
        label: "Swipe",
        color: true,
        hint: "A band of your color sweeps across the keys.",
      },
      {
        value: "sun",
        label: "Sun",
        hint: "Warm orange and yellow drift across the keys.",
      },
      {
        value: "twilight",
        label: "Twilight",
        hint: "Purple and blue drift across the keys.",
      },
    ],
  },
  {
    group: "On key press",
    items: [
      {
        value: "fade",
        label: "Fade",
        color: true,
        hint: "Keys light up in your color when pressed, then fade.",
      },
      {
        value: "explosion",
        label: "Explosion",
        color: true,
        hint: "Each key press sends a ring of your color outward.",
      },
      {
        value: "flame",
        label: "Flame",
        hint: "Pressed keys flare yellow and burn down to red.",
      },
    ],
  },
];
const effect = (v) =>
  kbEffectGroups.flatMap((g) => g.items).find((e) => e.value === v) ||
  kbEffectGroups[0].items[0];
const effectName = (v) => effect(v).label;
function KeyPainter({ config, save }) {
  const [brush, setBrush] = useState("#FF595E");
  const valid = /^#[\da-f]{6}$/i.test(brush);
  // A stroke paints every key the pointer crosses and saves once on release.
  // Starting on a key that already has the brush color erases instead.
  const [stroke, setStroke] = useState(null);
  const keys = stroke?.keys || config.keys;
  const apply = (from, led, erase) => {
    const next = { ...from };
    if (erase) delete next[led];
    else next[led] = brush.slice(1).toUpperCase();
    return next;
  };
  const isBrush = (led) => config.keys[led] === brush.slice(1).toUpperCase();
  const start = (led) =>
    setStroke({
      erase: isBrush(led),
      keys: apply(config.keys, led, isBrush(led)),
    });
  const extend = (led) =>
    setStroke((s) => s && { ...s, keys: apply(s.keys, led, s.erase) });
  useEffect(() => {
    if (!stroke) return;
    const end = () => {
      setStroke(null);
      save({ ...config, keys: stroke.keys, keyboard_rgb: true }, "");
    };
    const cancel = () => setStroke(null);
    window.addEventListener("pointerup", end);
    window.addEventListener("pointercancel", cancel);
    return () => {
      window.removeEventListener("pointerup", end);
      window.removeEventListener("pointercancel", cancel);
    };
  }, [stroke, config, save]);
  const used = Object.entries(
    Object.values(keys).reduce((n, c) => ({ ...n, [c]: (n[c] || 0) + 1 }), {}),
  ).sort((a, b) => b[1] - a[1]);
  return (
    <Panel>
      <SectionTitle
        title="Key colors"
        description="Click a key to paint it, or hold and drag across several. Start on a key that already has this color to erase."
      />
      <Group align="end" mb="md">
        <ColorInput
          label={hinted("Paint color", "The color a click puts on a key.")}
          format="hex"
          value={brush}
          onChange={setBrush}
          swatches={swatches}
          flex={1}
        />
        <Button
          variant="default"
          disabled={!Object.keys(config.keys).length}
          onClick={() => save({ ...config, keys: {} }, "Key colors cleared")}
        >
          Clear key colors
        </Button>
      </Group>
      <div className={css.keyboard}>
        <div className={css.keyboardGrid}>
          {keyboardRows.map((row, r) => (
            <div key={r} className={css.keyRow}>
              {row.map((k, i) => {
                if (typeof k === "number")
                  return (
                    <span
                      key={`${r}-${i}`}
                      style={{ gridColumn: `span ${k * 4}` }}
                    />
                  );
                const [label, led, w = 1, name = label] = k;
                const color = keys[led] || config.color;
                return (
                  <button
                    key={led}
                    className={css.key}
                    style={{
                      gridColumn: `span ${w * 4}`,
                      "--key": "#" + color,
                      "--legend": legend(color),
                    }}
                    disabled={!valid}
                    aria-label={`${name}: #${color}`}
                    aria-pressed={!!keys[led]}
                    onPointerDown={(e) => {
                      if (e.button !== 0) return;
                      // Touch captures the pointer; release it so other keys see the drag.
                      if (e.currentTarget.hasPointerCapture(e.pointerId))
                        e.currentTarget.releasePointerCapture(e.pointerId);
                      start(led);
                    }}
                    onPointerEnter={() => extend(led)}
                    onClick={(e) => {
                      // Enter or Space: pointer clicks were handled above.
                      if (e.detail === 0)
                        save(
                          {
                            ...config,
                            keyboard_rgb: true,
                            keys: apply(config.keys, led, isBrush(led)),
                          },
                          "",
                        );
                    }}
                  >
                    {shifted[label] && (
                      <small className={css.keyShift}>{shifted[label]}</small>
                    )}
                    {label}
                  </button>
                );
              })}
            </div>
          ))}
        </div>
      </div>
      {used.length > 0 && (
        <div className={css.usedColors}>
          {used.map(([c, n]) => (
            <button
              key={c}
              aria-label={`Paint with #${c}, on ${n} keys`}
              aria-pressed={brush.toUpperCase() === "#" + c}
              onClick={() => setBrush("#" + c)}
            >
              <i style={{ background: "#" + c }} />#{c} <small>{n}</small>
            </button>
          ))}
        </div>
      )}
    </Panel>
  );
}
// Legends glow in the key's color; an unlit key gets a dim gray legend.
const legend = (hex) => {
  const [r, g, b] = hexRgb("#" + hex);
  return Math.max(r, g, b) < 40 ? "#4b534e" : "#" + hex;
};
const shifted = {
  "`": "~",
  1: "!",
  2: "@",
  3: "#",
  4: "$",
  5: "%",
  6: "^",
  7: "&",
  8: "*",
  9: "(",
  0: ")",
  "-": "_",
  "=": "+",
  "[": "{",
  "]": "}",
  "\\": "|",
  ";": ":",
  "'": '"',
  ",": "<",
  ".": ">",
  "/": "?",
};
// OpenRGB's Glorious wireless modes. colors = [min, max] colors the effect takes.
const mouseEffects = [
  { value: "4", label: "Solid", colors: [1, 1] },
  { value: "5", label: "Breathing", colors: [1, 1], speed: true },
  {
    value: "3",
    label: "Breathing, several colors",
    colors: [2, 7],
    speed: true,
  },
  { value: "2", label: "Spectrum cycle", colors: [0, 0], speed: true },
  { value: "1", label: "Rainbow wave", colors: [0, 0], speed: true },
  { value: "8", label: "Wave", colors: [0, 0], speed: true },
  { value: "6", label: "Tail", colors: [0, 0], speed: true },
  { value: "7", label: "Rave", colors: [1, 2], speed: true },
  { value: "0", label: "Off", colors: [0, 0] },
];
const swatches = [
  "#FF0000",
  "#FF7A00",
  "#FFD500",
  "#00FF00",
  "#00DDFF",
  "#0000FF",
  "#8B5CF6",
  "#FF009D",
  "#FFFFFF",
  "#B9F77F",
];
const rgbHex = (c) =>
  "#" + c.map((x) => x.toString(16).padStart(2, "0")).join("");
const hexRgb = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
function MouseLighting({ write, config, save }) {
  const synced = config.sync_mouse;
  const [sent] = useState(() => lastSent().Lighting),
    [effect, setEffect] = useState(String(sent?.effect ?? 4)),
    [colors, setColors] = useState(sent?.colors.map(rgbHex) ?? ["#B9F77F"]),
    [rate, setRate] = useState(sent?.rate ?? 50),
    [brightness, setBrightness] = useState(sent?.brightness ?? 100),
    [split, setSplit] = useState(sent?.wireless != null),
    [air, setAir] = useState(sent?.wireless ?? 100);
  const fx = mouseEffects.find((e) => e.value === effect);
  const [min, max] = fx.colors;
  const pickEffect = (v) => {
    const next = mouseEffects.find((e) => e.value === v) || mouseEffects[0];
    setEffect(next.value);
    setColors((c) => {
      const kept = c.slice(0, next.colors[1]);
      while (kept.length < next.colors[0])
        kept.push(swatches[kept.length % swatches.length]);
      return kept;
    });
  };
  const valid = colors.every((c) => /^#[\da-f]{6}$/i.test(c));
  return (
    <Panel>
      <SectionTitle
        title="Mouse lighting"
        description="Saved on the mouse when you apply, so it stays after a restart."
      />
      <div className={css.settingRow}>
        <div>
          <strong>
            {hinted(
              "Sync with keyboard",
              "Each keyboard change goes to the mouse as its closest built-in effect. Static, Per-key and the key-press effects become Solid in the main color (painted keys aren't copied). Breathing, Spectrum cycle and Rainbow wave use the mouse's own versions; Sun and Twilight fade between their two colors, Confetti becomes Spectrum cycle, Swipe becomes Tail and Flame becomes Rave. The mouse runs effects on its own timer, so animations won't stay in step. Every change is a write to the mouse's memory.",
            )}
          </strong>
          <p>The mouse follows the keyboard's effect and color.</p>
        </div>
        <Switch
          aria-label="Sync with keyboard"
          checked={synced}
          onChange={(e) =>
            save(
              { ...config, sync_mouse: e.currentTarget.checked },
              e.currentTarget.checked ? "Mouse synced" : "Mouse sync off",
            )
          }
        />
      </div>
      {synced ? (
        <Alert color="gray" icon={<CircleAlert size={18} />}>
          Synced with the keyboard. Turn sync off to set the mouse on its own.
        </Alert>
      ) : (
        <>
          <Select
            label={hinted(
              "Effect",
              "Solid: one color. Breathing: one color fading in and out. Breathing, several colors: fades between 2 to 7 colors. Spectrum cycle: fades through every color. Rainbow wave, Wave, Tail and Rave: moving patterns. Off saves the most battery.",
            )}
            data={mouseEffects}
            value={effect}
            onChange={(v) => pickEffect(v)}
          />
          {colors.map((c, i) => (
            <Group key={i} mt="md" align="end">
              <ColorInput
                label={max > 1 ? `Color ${i + 1}` : "Color"}
                value={c}
                onChange={(v) =>
                  setColors((x) => x.map((y, j) => (j === i ? v : y)))
                }
                format="hex"
                swatches={swatches}
                flex={1}
              />
              {colors.length > min && (
                <ActionIcon
                  variant="subtle"
                  color="red"
                  size="lg"
                  mb={4}
                  aria-label={`Remove color ${i + 1}`}
                  onClick={() => setColors((x) => x.filter((_, j) => j !== i))}
                >
                  <Trash2 size={16} />
                </ActionIcon>
              )}
            </Group>
          ))}
          {colors.length < max && (
            <Button
              mt="sm"
              variant="subtle"
              leftSection={<Plus size={15} />}
              onClick={() =>
                setColors((x) => [...x, swatches[x.length % swatches.length]])
              }
            >
              Add color
            </Button>
          )}
          {fx.speed && (
            <>
              <div className={css.sliderLabel}>
                <b>{hinted("Speed", "How fast the effect moves.")}</b>
                <span>{rate}%</span>
              </div>
              <Slider
                min={0}
                max={100}
                value={rate}
                onChange={setRate}
                color="lime"
              />
            </>
          )}
          {effect !== "0" && (
            <>
              <div className={css.sliderLabel}>
                <b>
                  {hinted(
                    split ? "Cable brightness" : "Brightness",
                    split
                      ? "Brightness while the mouse is plugged in."
                      : "Used both on the cable and on wireless. Lower brightness lasts longer on battery.",
                  )}
                </b>
                <span>{brightness}%</span>
              </div>
              <Slider
                min={0}
                max={100}
                value={brightness}
                onChange={setBrightness}
                color="lime"
              />
              <Switch
                mt="md"
                label="Separate wireless brightness"
                checked={split}
                onChange={(e) => setSplit(e.currentTarget.checked)}
              />
              {split && (
                <>
                  <div className={css.sliderLabel}>
                    <b>
                      {hinted(
                        "Wireless brightness",
                        "Brightness on battery. Lower lasts longer.",
                      )}
                    </b>
                    <span>{air}%</span>
                  </div>
                  <Slider
                    min={0}
                    max={100}
                    value={air}
                    onChange={setAir}
                    color="lime"
                  />
                </>
              )}
            </>
          )}
          <Button
            mt="xl"
            disabled={!valid}
            onClick={() =>
              write({
                Lighting: {
                  effect: +effect,
                  colors: colors.map(hexRgb),
                  rate,
                  brightness,
                  wireless: split ? air : null,
                },
              })
            }
          >
            Apply mouse lighting
          </Button>
        </>
      )}
    </Panel>
  );
}
// A motherboard zone shows one color at a time, so it only offers effects that work that way.
const zoneEffects = [
  { value: "off", label: "Off" },
  ...["static", "breathing", "spectrum", "sun", "twilight"].map((value) => ({
    value,
    label: effectName(value),
  })),
];
const zoneLabel = (z) => zoneEffects.find((e) => e.value === z.effect).label;
const withZone = (config, i, part) => ({
  ...config,
  zones: config.zones.map((z, j) => (j === i ? { ...z, ...part } : z)),
});
function SyncRow({ name, text, ...rest }) {
  return (
    <div className={css.settingRow}>
      <div>
        <strong>{name}</strong>
        <p>{text}</p>
      </div>
      <Switch aria-label={`Sync ${name}`} {...rest} />
    </div>
  );
}
function SyncPanel({ config, save }) {
  const { board_rgb, gpu, gpu_rgb, keyboard_rgb, sync_mouse, zones } = config;
  const all = (on) =>
    save(
      {
        ...config,
        keyboard_rgb: on || keyboard_rgb,
        sync_mouse: on,
        board_rgb: on || board_rgb,
        zones: zones.map((z) => ({ ...z, sync: on })),
        gpu_rgb: on || gpu_rgb,
        gpu: { ...gpu, sync: on },
      },
      on ? "Everything synced" : "Sync off",
    );
  const followers =
    +sync_mouse +
    +(gpu_rgb && gpu.sync) +
    (board_rgb ? zones.filter((z) => z.sync).length : 0);
  const painted = config.kb_effect === "perkey";
  return (
    <Panel>
      <SectionTitle
        title="One look for everything"
        description="Pick a color or effect and every part switched on below changes right away."
      />
      <LookControls
        look={sharedLook(config)}
        source={config}
        effects={kbEffectGroups}
        onChange={(part) =>
          save(
            withShared(
              config,
              // Painted keys would hide a new color, so show it on all of them.
              painted && part.color ? { ...part, effect: "static" } : part,
            ),
            "",
          )
        }
      />
      {painted && (
        <p className={css.note}>
          Your painted keys show on the keyboard only. Picking a color here
          covers them; choose Per-key to bring them back.
        </p>
      )}
      <div className={css.subsection}>
        <SectionTitle
          title="What follows it"
          action={
            <Group gap="sm">
              <Button
                color="lime"
                disabled={keyboard_rgb && followers === zones.length + 2}
                onClick={() => all(true)}
              >
                Sync all
              </Button>
              <Button
                variant="default"
                disabled={!followers}
                onClick={() => all(false)}
              >
                Unsync all
              </Button>
            </Group>
          }
        />
        <SyncRow
          name="Keyboard"
          text={
            keyboard_rgb
              ? "Changes live while the app runs."
              : "Off, so it shows the lighting saved on the keyboard."
          }
          checked={keyboard_rgb}
          onChange={(e) =>
            save({ ...config, keyboard_rgb: e.currentTarget.checked }, "")
          }
        />
        <SyncRow
          name="Mouse"
          text="Uses its closest built-in effect. Every change is saved to the mouse's memory."
          checked={sync_mouse}
          onChange={(e) =>
            save({ ...config, sync_mouse: e.currentTarget.checked }, "")
          }
        />
        <SyncRow
          name="Graphics card"
          text="One color at a time."
          checked={gpu_rgb && gpu.sync}
          onChange={(e) => {
            const sync = e.currentTarget.checked;
            save(
              { ...config, gpu_rgb: gpu_rgb || sync, gpu: { ...gpu, sync } },
              "",
            );
          }}
        />
        {!board_rgb && (
          <Alert mt="sm" color="gray" icon={<CircleAlert size={18} />}>
            Turn on motherboard lighting in the Motherboard tab to sync these,
            or use Sync all.
          </Alert>
        )}
        {boardZones.map(({ name, hint }, i) => (
          <SyncRow
            key={name}
            name={name}
            text={hint}
            disabled={!board_rgb}
            checked={board_rgb && zones[i].sync}
            onChange={(e) =>
              save(withZone(config, i, { sync: e.currentTarget.checked }), "")
            }
          />
        ))}
      </div>
    </Panel>
  );
}
function ZoneEditor({ name, config, zone, onSave }) {
  const shared = sharedLook(config);
  // A synced zone shows the shared look; an effect it can't play starts from Static.
  const look = !zone.sync
    ? zone
    : {
        ...shared,
        effect: zoneEffects.some((e) => e.value === shared.effect)
          ? shared.effect
          : "static",
      };
  return (
    <div className={css.subsection}>
      <h3>{name}</h3>
      <SyncRow
        name="Sync with keyboard"
        aria-label={`Sync ${name} with keyboard`}
        text={
          zone.sync
            ? "Change anything below to give this zone its own look."
            : "This zone has its own look."
        }
        checked={zone.sync}
        onChange={(e) => onSave({ sync: e.currentTarget.checked })}
      />
      <LookControls
        look={look}
        source={config}
        effects={zoneEffects}
        onChange={(part) => onSave({ ...look, ...part, sync: false })}
      />
    </div>
  );
}
function LightsSwitch({ hint, status, device, checked, onChange }) {
  return (
    <div className={css.settingRow}>
      <div>
        <strong>{hinted("Control these lights", hint)}</strong>
        <p>{status}</p>
      </div>
      <Switch
        aria-label={`Control ${device} lights`}
        checked={checked}
        onChange={(e) => onChange(e.currentTarget.checked)}
      />
    </div>
  );
}
function BoardLighting({ config, save, board }) {
  const [picked, setPicked] = useState(0);
  const { name } = boardZones[picked];
  return (
    <Panel>
      <SectionTitle
        title="Motherboard lighting"
        description="Case fans and strips plugged into the motherboard, and the board's own lights."
      />
      <LightsSwitch
        hint="While the app runs, it sends each zone's color to the motherboard. Nothing is saved to the board. Turning this off leaves the last colors on until the PC restarts or another app changes them."
        status={config.board_rgb || !board.present ? board.status : "Off"}
        device="motherboard"
        checked={config.board_rgb}
        onChange={(on) =>
          save(
            { ...config, board_rgb: on },
            on ? "Motherboard lighting on" : "Motherboard lighting off",
          )
        }
      />
      {config.board_rgb && (
        <>
          <div className={css.zoneGrid}>
            {boardZones.map((b, i) => {
              const z = config.zones[i];
              const on = z.sync ? config.rgb_enabled : z.effect !== "off";
              return (
                <button
                  key={b.name}
                  className={`${css.profileCard} ${i === picked ? css.profileSelected : ""}`}
                  aria-pressed={i === picked}
                  onClick={() => setPicked(i)}
                >
                  <i
                    className={css.swatch}
                    style={{
                      background: "#" + (z.sync ? config.color : z.color),
                      opacity: on ? 1 : 0.25,
                    }}
                  />
                  <span>
                    <strong>{b.name}</strong>
                    <small>{z.sync ? "Synced" : zoneLabel(z)}</small>
                  </span>
                </button>
              );
            })}
          </div>
          <ZoneEditor
            key={picked}
            name={name}
            config={config}
            zone={config.zones[picked]}
            onSave={(part) => save(withZone(config, picked, part), "")}
          />
        </>
      )}
    </Panel>
  );
}
function GpuLighting({ config, save, gpu }) {
  return (
    <Panel>
      <SectionTitle
        title="Graphics card lighting"
        description="The light on your Gigabyte RTX 3070 Eagle. It shows one color at a time."
      />
      <LightsSwitch
        hint="While the app runs, it sends the color to the card through NVIDIA's driver. Nothing is saved to the card. Turning this off leaves the last color on until the PC restarts or another app changes it."
        status={config.gpu_rgb ? gpu.status : "Off"}
        device="graphics card"
        checked={config.gpu_rgb}
        onChange={(on) =>
          save(
            { ...config, gpu_rgb: on },
            on ? "Graphics card lighting on" : "Graphics card lighting off",
          )
        }
      />
      {config.gpu_rgb && (
        <ZoneEditor
          name="Graphics card"
          config={config}
          zone={config.gpu}
          onSave={(part) =>
            save({ ...config, gpu: { ...config.gpu, ...part } }, "")
          }
        />
      )}
    </Panel>
  );
}
function LightingPage({ config, save, write, saveToKeyboard, board, gpu }) {
  const [tab, setTab] = useState("sync");
  return (
    <>
      <PageHeading
        title="Lighting studio"
        description="Set each part on its own tab, or sync them together."
      />
      <Tabs value={tab} onChange={setTab} color="lime">
        <Tabs.List mb="lg">
          <Tabs.Tab value="sync" leftSection={<RefreshCw size={16} />}>
            Sync
          </Tabs.Tab>
          <Tabs.Tab value="keyboard" leftSection={<Keyboard size={16} />}>
            Keyboard
          </Tabs.Tab>
          <Tabs.Tab value="mouse" leftSection={<Mouse size={16} />}>
            Mouse
          </Tabs.Tab>
          <Tabs.Tab value="board" leftSection={<CircuitBoard size={16} />}>
            Motherboard
          </Tabs.Tab>
          <Tabs.Tab value="gpu" leftSection={<Microchip size={16} />}>
            Graphics card
          </Tabs.Tab>
        </Tabs.List>
        <Tabs.Panel value="sync">
          <SyncPanel config={config} save={save} />
        </Tabs.Panel>
        <Tabs.Panel value="keyboard">
          <div className={css.lightingDevice}>
            <img src={devices[2].image} alt="HyperX keyboard" />
            <span>HYPERX · LIVE RGB</span>
          </div>
          <Stack gap={18}>
            <KeyboardControls
              config={config}
              save={save}
              saveToKeyboard={saveToKeyboard}
            />
            {config.kb_effect === "perkey" && (
              <KeyPainter config={config} save={save} />
            )}
          </Stack>
        </Tabs.Panel>
        <Tabs.Panel value="mouse">
          <div className={css.lightingDevice}>
            <img src={devices[0].image} alt="Glorious mouse" />
            <span>GLORIOUS · ONBOARD RGB</span>
          </div>
          <MouseLighting write={write} config={config} save={save} />
        </Tabs.Panel>
        <Tabs.Panel value="board">
          <BoardLighting config={config} save={save} board={board} />
        </Tabs.Panel>
        <Tabs.Panel value="gpu">
          <GpuLighting config={config} save={save} gpu={gpu} />
        </Tabs.Panel>
      </Tabs>
    </>
  );
}
function ProfilesPage({ config, save, pick }) {
  const [name, setName] = useState("");
  const clean = name.trim();
  const taken = config.profiles.some(
    (p) => p.name.toLowerCase() === clean.toLowerCase(),
  );
  const add = () => {
    save(
      {
        ...config,
        profile: clean,
        profiles: [...config.profiles, { name: clean, ...lit(config) }],
      },
      `${clean} profile added`,
    );
    setName("");
  };
  const remove = (p) => {
    const profiles = config.profiles.filter((x) => x.name !== p.name);
    if (config.profile !== p.name)
      return save({ ...config, profiles }, `${p.name} profile deleted`);
    const main = profiles.find((x) => x.name === "Main");
    save(
      {
        ...config,
        profiles,
        profile: "Main",
        ...lit(main),
      },
      `${p.name} profile deleted`,
    );
  };
  return (
    <>
      <PageHeading
        title="Profiles"
        description="A profile saves your keyboard lighting: effect, colors, key colors, speed and brightness. Everything you sync follows it. Changes on the Keyboard tab go to the active profile."
      />
      {!profileShows(config) && (
        <Alert mb="lg" color="gray" icon={<CircleAlert size={18} />}>
          Nothing follows your profile yet. Turn on keyboard live control, or
          sync another part, under Lighting.
        </Alert>
      )}
      <div className={css.profileList}>
        {config.profiles.map((p) => (
          <div key={p.name} className={css.profileRow}>
            <ProfileCard
              profile={p}
              active={config.profile === p.name}
              onClick={() => pick(p)}
            />
            {p.name !== "Main" && (
              <ActionIcon
                variant="subtle"
                color="red"
                size="lg"
                aria-label={`Delete ${p.name} profile`}
                onClick={() => remove(p)}
              >
                <Trash2 size={17} />
              </ActionIcon>
            )}
          </div>
        ))}
      </div>
      <Panel>
        <SectionTitle
          title="New profile"
          description="Starts as a copy of your current lighting."
        />
        <Group align="start">
          <TextInput
            aria-label="Profile name"
            placeholder="Profile name"
            value={name}
            maxLength={32}
            onChange={(e) => setName(e.currentTarget.value)}
            error={taken && "You already have a profile with this name"}
            flex={1}
          />
          <Button
            leftSection={<Plus size={16} />}
            disabled={!clean || taken || config.profiles.length >= 12}
            onClick={add}
          >
            Add profile
          </Button>
        </Group>
      </Panel>
    </>
  );
}
function ActivityPage({ notices, history, low, call }) {
  return (
    <>
      <PageHeading
        title="Activity"
        description="Battery history and device notifications."
      />
      <div className={css.twoCol}>
        <Panel>
          <SectionTitle
            title="Notification log"
            action={
              <Button
                variant="light"
                size="xs"
                leftSection={<Bell size={14} />}
                onClick={() => call(api.test, "Notification test requested")}
              >
                Test
              </Button>
            }
          />
          <NoticeList notices={notices.slice(0, 30)} />
        </Panel>
        <Panel>
          <SectionTitle title="Battery history" />
          <BatteryChart history={history} low={low} />
        </Panel>
      </div>
    </>
  );
}
function SettingsPage({ config, save, inventory, call }) {
  const [draft, setDraft] = useState(config);
  useEffect(() => setDraft(config), [config]);
  const patch = (key, v) => setDraft((x) => ({ ...x, [key]: v }));
  return (
    <>
      <PageHeading
        title="Settings"
        description="Control notification thresholds, background service and hardware diagnostics."
      />
      <div className={css.twoCol}>
        <Panel>
          <SectionTitle
            title="Battery alerts"
            description="One alert each time a battery crosses a threshold."
          />
          <div className={css.twoFields}>
            <NumberInput
              label={hinted(
                "Low battery (%)",
                "You get one notification when a battery drops to this level.",
              )}
              min={5}
              max={90}
              value={draft.low}
              onChange={(v) => patch("low", v)}
            />
            <NumberInput
              label={hinted(
                "Critical (%)",
                "A second notification when the battery gets this low.",
              )}
              min={1}
              max={Math.max(1, draft.low - 1)}
              value={draft.critical}
              onChange={(v) => patch("critical", v)}
            />
          </div>
          <NumberInput
            mt="md"
            label="Scan interval (seconds)"
            description="How often to look for devices and read the mouse battery."
            min={60}
            max={600}
            value={draft.interval}
            onChange={(v) => patch("interval", v)}
          />
          <div className={css.settingRow}>
            <div>
              <strong>Mute notifications</strong>
              <p>No Windows notifications. Alerts still appear in Activity.</p>
            </div>
            <Switch
              aria-label="Mute notifications"
              checked={draft.quiet}
              onChange={(e) => patch("quiet", e.currentTarget.checked)}
            />
          </div>
          <Button onClick={() => save(draft)}>Save settings</Button>
        </Panel>
        <Panel>
          <SectionTitle
            title="Application"
            description="Closing this window keeps monitoring running in the tray."
          />
          <div className={css.settingRow}>
            <div>
              <strong>Launch at Windows startup</strong>
              <p>Run in the tray without opening the dashboard.</p>
            </div>
            <Switch
              aria-label="Launch at Windows startup"
              checked={draft.startup}
              onChange={(e) => patch("startup", e.currentTarget.checked)}
            />
          </div>
          <Button variant="light" onClick={() => save(draft)}>
            Save startup preference
          </Button>
          <div className={css.settingRow}>
            <div>
              <strong>Hide dashboard</strong>
              <p>Close this window. Monitoring continues in the tray.</p>
            </div>
            <ActionIcon
              variant="default"
              size="lg"
              aria-label="Hide dashboard"
              onClick={() => call(api.close)}
            >
              <Minus size={18} />
            </ActionIcon>
          </div>
          <Button
            color="red"
            variant="light"
            leftSection={<Power size={16} />}
            onClick={() => call(api.quit)}
          >
            Quit application
          </Button>
        </Panel>
      </div>
      <Panel className={css.inventory}>
        <SectionTitle
          title="Hardware diagnostics"
          description="Exact device IDs and HID report details; no serial numbers."
        />
        <div className={css.historyTable}>
          <Table>
            <Table.Thead>
              <Table.Tr>
                {[
                  "VID",
                  "PID",
                  "Interface",
                  "Usage page",
                  "Input",
                  "Output",
                  "Feature",
                ].map((x) => (
                  <Table.Th key={x}>{x}</Table.Th>
                ))}
              </Table.Tr>
            </Table.Thead>
            <Table.Tbody>
              {Array.isArray(inventory) &&
                inventory.map((d, i) => (
                  <Table.Tr key={i}>
                    {[
                      d.vid,
                      d.pid,
                      d.interface,
                      d.usage_page,
                      d.input_report_length,
                      d.output_report_length,
                      d.feature_report_length,
                    ].map((v, j) => (
                      <Table.Td key={j}>{v ?? "—"}</Table.Td>
                    ))}
                  </Table.Tr>
                ))}
            </Table.Tbody>
          </Table>
        </div>
      </Panel>
    </>
  );
}
export default App;
