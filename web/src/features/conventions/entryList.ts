import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";

/** The entries that one command lists for a project, with whether they are read and what failed. */
export function createEntryList<Entry>(command: string, project: number) {
  const [entries, setEntries] = createSignal<readonly Entry[]>([]);
  const [loaded, setLoaded] = createSignal(false);
  const [failure, setFailure] = createSignal<Failure | null>(null);
  const load = async (): Promise<void> => {
    try {
      const answer = await runCommand<{ entries: readonly Entry[] }>(command, { project });
      setEntries(answer.entries);
    } catch (error) {
      setFailure(failed(error));
    }
    setLoaded(true);
  };
  return { entries, loaded, failure, load };
}
