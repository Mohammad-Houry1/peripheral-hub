import React, { useState } from "react";
import { ActionIcon, Button, Stack, TextInput } from "@mantine/core";
import { Check, Pencil, Trash2, X } from "lucide-react";
import CardGrid from "../../components/CardGrid";
import Panel from "../../components/Panel";
import ProfileCard from "../../components/ProfileCard";
import Row from "../../components/Row";
import SectionTitle from "../../components/SectionTitle";
import { profileOf, profileShows } from "../../lighting";
import css from "./ProfilesPage.module.css";

export default function ProfilesPage({ config, save, pick }) {
  const [name, setName] = useState("");
  const [renaming, setRenaming] = useState(null); // { from, to }
  const clean = name.trim();
  const exists = (n, except) =>
    config.profiles.some(
      (p) => p.name !== except && p.name.toLowerCase() === n.toLowerCase(),
    );
  const taken = exists(clean);
  const to = renaming?.to.trim();
  const rename = () => {
    const { from } = renaming;
    if (!to || exists(to, from)) return;
    setRenaming(null);
    if (to === from) return;
    save(
      {
        ...config,
        profile: config.profile === from ? to : config.profile,
        profiles: config.profiles.map((p) =>
          p.name === from ? { ...p, name: to } : p,
        ),
      },
      `${from} is now ${to}`,
    );
  };
  const add = () => {
    save(
      {
        ...config,
        profile: clean,
        profiles: [...config.profiles, { name: clean, ...profileOf(config) }],
      },
      `${clean} profile added`,
    );
    setName("");
  };
  const remove = (p) => {
    const profiles = config.profiles.filter((x) => x.name !== p.name);
    const index = config.profiles.indexOf(p);
    const active = config.profile === p.name;
    const deleted = {
      text: `${p.name} profile deleted`,
      // Works on the settings as they are when Undo is clicked.
      undo: (now, save) => {
        const name = p.name.toLowerCase();
        if (now.profiles.some((x) => x.name.toLowerCase() === name)) return;
        save(
          {
            ...now,
            profiles: now.profiles.toSpliced(index, 0, p),
            ...(active && { profile: p.name, ...profileOf(p) }),
          },
          `${p.name} profile restored`,
        );
      },
    };
    if (!active) return save({ ...config, profiles }, deleted);
    const main = profiles.find((x) => x.name === "Main");
    save(
      {
        ...config,
        profiles,
        profile: "Main",
        ...profileOf(main),
      },
      deleted,
    );
  };
  return (
    <Stack gap="md">
      <section>
        <SectionTitle
          title="Saved profiles"
          description={
            profileShows(config)
              ? "A profile saves all your lighting, each part's own look included, and your mouse settings such as DPI. Changes you make go to the active profile."
              : "Profiles don't change anything yet. Turn on keyboard live control, or sync another part, under Lighting."
          }
        />
        <CardGrid>
          {config.profiles.map((p) =>
            renaming?.from === p.name ? (
              <div key={p.name} className={css.rename}>
                <TextInput
                  aria-label={`New name for ${p.name}`}
                  autoFocus
                  maxLength={32}
                  value={renaming.to}
                  onChange={(e) =>
                    setRenaming({ ...renaming, to: e.currentTarget.value })
                  }
                  onKeyDown={(e) => {
                    if (e.key === "Enter") rename();
                    if (e.key === "Escape") setRenaming(null);
                  }}
                  error={
                    exists(to, p.name) &&
                    "You already have a profile with this name"
                  }
                  flex={1}
                />
                <ActionIcon
                  aria-label="Save name"
                  disabled={!to || exists(to, p.name)}
                  onClick={rename}
                >
                  <Check size={16} />
                </ActionIcon>
                <ActionIcon
                  aria-label="Cancel"
                  onClick={() => setRenaming(null)}
                >
                  <X size={16} />
                </ActionIcon>
              </div>
            ) : (
              <ProfileCard
                key={p.name}
                profile={p}
                active={config.profile === p.name}
                onClick={() => pick(p)}
              >
                {p.name !== "Main" && (
                  <>
                    <ActionIcon
                      aria-label={`Rename ${p.name} profile`}
                      onClick={() => setRenaming({ from: p.name, to: p.name })}
                    >
                      <Pencil size={16} />
                    </ActionIcon>
                    <ActionIcon
                      aria-label={`Delete ${p.name} profile`}
                      onClick={() => remove(p)}
                    >
                      <Trash2 size={16} />
                    </ActionIcon>
                  </>
                )}
              </ProfileCard>
            ),
          )}
        </CardGrid>
      </section>
      <Panel>
        <SectionTitle title="New profile" />
        <Row
          name="Name"
          text="The new profile starts as a copy of your current settings."
        >
          <TextInput
            aria-label="Profile name"
            value={name}
            maxLength={32}
            onChange={(e) => setName(e.currentTarget.value)}
            error={taken && "You already have a profile with this name"}
          />
          <Button
            flex="none"
            disabled={!clean || taken || config.profiles.length >= 12}
            onClick={add}
          >
            Add profile
          </Button>
        </Row>
      </Panel>
    </Stack>
  );
}
