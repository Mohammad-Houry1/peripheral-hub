import React from "react";
import { ArrowUpRight, Zap } from "lucide-react";
import NoDevices from "../../components/NoDevices";
import NoticeList from "../../components/NoticeList";
import Panel from "../../components/Panel";
import ProfileCard from "../../components/ProfileCard";
import SectionTitle from "../../components/SectionTitle";
import { emptyReading } from "../../devices";
import { profileShows } from "../../lighting";
import { isAlert } from "../../readings";
import DeviceCard from "./components/DeviceCard";
import PcLights from "./components/PcLights";
import css from "../../App.module.css";

export default function OverviewPage({
  config,
  snapshot,
  notices,
  parts,
  devices,
  present,
  pick,
  go,
}) {
  return (
    <>
      <div className={css.hero}>
        <div>
          <div className={css.eyebrow}>DEVICE CONTROL CENTER</div>
          <h1>
            Your setup<span>.</span>
          </h1>
          <p>Battery, lighting and settings in one place.</p>
        </div>
        <div className={css.heroMeta}>
          <div className={css.metric}>
            <span>DEVICES DETECTED</span>
            <strong>
              {present}
              <small> / {devices.length}</small>
            </strong>
          </div>
          <div className={css.metric}>
            <span>ACTIVE PROFILE</span>
            <strong className={css.profileValue}>{config.profile}</strong>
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
            last={snapshot[`${d.id}_last`]}
            estimate={snapshot[`${d.id}_est`]}
            config={config}
            onOpen={() => go(d.id)}
          />
        ))}
      </div>
      {!Object.keys(parts).length && <NoDevices />}
      <PcLights parts={parts} config={config} snapshot={snapshot} go={go} />
      <div className={css.bottomGrid}>
        <Panel>
          <SectionTitle
            title="Quick profiles"
            action={
              <button className={css.textButton} onClick={() => go("profiles")}>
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
              <button className={css.textButton} onClick={() => go("activity")}>
                View all <ArrowUpRight size={15} />
              </button>
            }
          />
          <NoticeList notices={notices.filter(isAlert).slice(0, 3)} />
        </Panel>
      </div>
    </>
  );
}
