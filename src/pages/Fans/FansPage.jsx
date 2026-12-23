import React, { useEffect, useState } from "react";
import { Stack } from "@mantine/core";
import { api } from "../../api";
import FanCard from "./components/FanCard";
import FanControl from "./components/FanControl";

export default function FansPage({ first, fans, persist, call, ask }) {
  const [{ cards, running }, setState] = useState(first);
  useEffect(() => {
    let open = true;
    const read = () =>
      api.fans().then(
        (now) => open && setState(now),
        () => {}, // The next one may work.
      );
    read();
    const timer = setInterval(read, 2000);
    return () => {
      open = false;
      clearInterval(timer);
    };
  }, [fans]);
  const lowest = cards.map((c) => c.lowest).filter((l) => l != null);
  return (
    <Stack gap="md">
      {cards.map((card, i) => (
        <FanCard key={i} card={card} running={running} />
      ))}
      {lowest.length > 0 && (
        <FanControl
          fans={fans}
          lowest={Math.min(...lowest)}
          running={running}
          persist={persist}
          call={call}
          ask={ask}
        />
      )}
    </Stack>
  );
}
