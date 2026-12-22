import React, { useState } from "react";
import { ActionIcon, Alert, Button, Group, TextInput } from "@mantine/core";
import { Check, CircleAlert, Pencil, Plus, Trash2, X } from "lucide-react";
import PageHeading from "../../components/PageHeading";
import Panel from "../../components/Panel";
import ProfileCard from "../../components/ProfileCard";
import SectionTitle from "../../components/SectionTitle";
import { lit, profileShows } from "../../lighting";
import css from "../../App.module.css";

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
        profiles: [...config.profiles, { name: clean, ...lit(config) }],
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
            ...(active && { profile: p.name, ...lit(p) }),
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
        ...lit(main),
      },
      deleted,
    );
  };
  return (
    <>
      <PageHeading
        title="Profiles"
        description="A profile saves your keyboard lighting: effect, colors, key colors, speed and brightness. Everything you sync follows it. Lighting changes go to the active profile."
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
            {renaming?.from === p.name ? (
              <>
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
                  variant="subtle"
                  size="lg"
                  aria-label="Save name"
                  disabled={!to || exists(to, p.name)}
                  onClick={rename}
                >
                  <Check size={17} />
                </ActionIcon>
                <ActionIcon
                  variant="subtle"
                  color="gray"
                  size="lg"
                  aria-label="Cancel"
                  onClick={() => setRenaming(null)}
                >
                  <X size={17} />
                </ActionIcon>
              </>
            ) : (
              <>
                <ProfileCard
                  profile={p}
                  active={config.profile === p.name}
                  onClick={() => pick(p)}
                />
                {p.name !== "Main" && (
                  <>
                    <ActionIcon
                      variant="subtle"
                      color="gray"
                      size="lg"
                      aria-label={`Rename ${p.name} profile`}
                      onClick={() => setRenaming({ from: p.name, to: p.name })}
                    >
                      <Pencil size={16} />
                    </ActionIcon>
                    <ActionIcon
                      variant="subtle"
                      color="red"
                      size="lg"
                      aria-label={`Delete ${p.name} profile`}
                      onClick={() => remove(p)}
                    >
                      <Trash2 size={17} />
                    </ActionIcon>
                  </>
                )}
              </>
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
