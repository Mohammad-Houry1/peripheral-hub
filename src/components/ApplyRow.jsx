import React from "react";
import { Button } from "@mantine/core";
import Row from "./Row";

// Sends what was set above. Reset only fills in the defaults, so it has to be applied too.
export default function ApplyRow({
  what,
  text = "Nothing changes until you apply it. Reset fills in the defaults.",
  disabled,
  locked,
  onApply,
  onReset,
  onDiscard,
}) {
  return (
    <Row text={text}>
      {onDiscard && (
        <Button variant="default" px="xs" onClick={onDiscard}>
          Discard
        </Button>
      )}
      {onReset && (
        <Button
          variant="default"
          px="xs"
          aria-label={`Reset ${what}`}
          disabled={locked}
          onClick={onReset}
        >
          Reset
        </Button>
      )}
      <Button
        px="xs"
        aria-label={`Apply ${what}`}
        disabled={disabled || locked}
        onClick={onApply}
      >
        Apply
      </Button>
    </Row>
  );
}
