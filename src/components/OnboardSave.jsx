import React, { useState } from "react";
import { Button, Select, Switch } from "@mantine/core";
import { hinted } from "./hinted";
import css from "../App.module.css";

export default function OnboardSave({ config, saveToKeyboard }) {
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
