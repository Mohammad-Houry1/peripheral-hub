import React from "react";
import { Button, Stack } from "@mantine/core";
import CardGrid from "../../components/CardGrid";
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
import css from "./OverviewPage.module.css";

export default function OverviewPage({
  config,
  snapshot,
  notices,
  parts,
  devices,
  pick,
  go,
  call,
}) {
  return (
    <Stack gap="xl">
      <section>
        <SectionTitle title="Your devices" />
        <div className={css.devices}>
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
        {!Object.keys(parts).length && <NoDevices call={call} />}
      </section>
      <section>
        <SectionTitle
          title="Quick profiles"
          description={
            !profileShows(config) &&
            "Profiles don't change anything yet. Turn on live control or sync under Lighting."
          }
          action={
            <Button variant="default" onClick={() => go("profiles")}>
              Manage profiles
            </Button>
          }
        />
        <CardGrid>
          {config.profiles.map((p) => (
            <ProfileCard
              key={p.name}
              profile={p}
              active={config.profile === p.name}
              onClick={() => pick(p)}
            />
          ))}
        </CardGrid>
      </section>
      <PcLights parts={parts} config={config} snapshot={snapshot} go={go} />
      <section>
        <SectionTitle
          title="Recent activity"
          action={
            <Button variant="default" onClick={() => go("activity")}>
              View all
            </Button>
          }
        />
        <Panel>
          <NoticeList notices={notices.filter(isAlert).slice(0, 3)} />
        </Panel>
      </section>
    </Stack>
  );
}
