import React, { useState } from "react";
import { Button, Select } from "@mantine/core";
import Panel from "./Panel";
import Row from "./Row";
import SectionTitle from "./SectionTitle";
import SwitchRow from "./SwitchRow";

export default function OnboardSave({ config, unsaved, saveToKeyboard }) {
  const [profile, setProfile] = useState("1"),
    [game, setGame] = useState(false),
    [altTab, setAltTab] = useState(false);
  const keyPress = ["fade", "explosion", "flame"].includes(config.kb_effect);
  return (
    <Panel>
      <SectionTitle
        title="Save to keyboard"
        description="Stores the applied lighting in one of the keyboard's 3 profiles. The keyboard plays it whenever live control is off or the app is closed."
      />
      <SwitchRow
        name="Game mode"
        text="Blocks keys that can pull you out of a game while this profile is active."
        checked={game}
        onChange={setGame}
      />
      <SwitchRow
        name="Block Alt+Tab"
        text="Only while game mode is on."
        disabled={!game}
        checked={game && altTab}
        onChange={setAltTab}
      />
      <Row
        name="Keyboard profile"
        text={
          keyPress
            ? "Key-press effects run in the app, so they can't be saved."
            : unsaved && "Apply the lighting first."
        }
      >
        <Select
          aria-label="Keyboard profile"
          data={["1", "2", "3"]}
          value={profile}
          allowDeselect={false}
          onChange={(v) => setProfile(v || "1")}
        />
        <Button
          flex="none"
          disabled={keyPress || unsaved}
          onClick={() => saveToKeyboard(+profile, game, game && altTab)}
        >
          Save to profile {profile}
        </Button>
      </Row>
    </Panel>
  );
}
