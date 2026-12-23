import { useEffect, useMemo, useState } from "react";
import { same } from "./sent";

const differing = (next, config) =>
  Object.fromEntries(
    Object.entries(next).filter(([k, v]) => !same(v, config[k])),
  );
// Lighting that was picked but not applied yet. It stays while you look at other pages.
export default function useDraft(config, save) {
  const [changes, setChanges] = useState({});
  // Another profile brings its own look.
  useEffect(() => setChanges({}), [config.profile]);
  // What has been applied is no longer a change.
  useEffect(() => setChanges((c) => differing(c, config)), [config]);
  const draft = useMemo(() => ({ ...config, ...changes }), [config, changes]);
  return {
    config: draft,
    changed: Object.keys(changes).length > 0,
    edit: (next) => setChanges(differing(next, config)),
    apply: () => save(draft, "Lighting applied"),
    discard: () => setChanges({}),
  };
}
