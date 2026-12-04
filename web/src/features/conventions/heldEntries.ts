import { createMemo, createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { COMMAND, ENTRY_KEY_SEPARATOR, ENTRY_STATE, type EntryState } from "./consts";
import type { HeldEdited, HeldEntries, HeldEntry } from "./types";

/** What names a held violation: its rule and the two symbols. */
export const heldKey = (entry: HeldEntry): string =>
  [entry.rule, entry.from, entry.to].join(ENTRY_KEY_SEPARATOR);

/** The state of a held violation, from the newest scan. */
export const heldState = (entry: HeldEntry): EntryState =>
  entry.done ? ENTRY_STATE.done : ENTRY_STATE.open;

/** What the server takes to name a held violation: nothing but rule, from and to. */
const named = ({ rule, from, to }: HeldEntry) => ({ rule, from, to });

/** Removes `marked` from the held state; the failure, or `null` if it worked or nothing is marked. */
async function saveHeld(project: number, marked: readonly HeldEntry[]): Promise<Failure | null> {
  if (marked.length === 0) return null;
  try {
    await runCommand<HeldEdited>(COMMAND.heldEdit, { project, remove: marked.map(named) });
    return null;
  } catch (error) {
    return failed(error);
  }
}

/** The held violations of one project with the removals that are not saved yet; nothing is
 * written before `save` (ADR 0176). */
export function createHeldEdit(project: number) {
  const [entries, setEntries] = createSignal<readonly HeldEntry[]>([]);
  const [loaded, setLoaded] = createSignal(false);
  const [failure, setFailure] = createSignal<Failure | null>(null);
  const [removed, setRemoved] = createSignal<ReadonlySet<string>>(new Set<string>());
  const marked = createMemo(() => entries().filter((entry) => removed().has(heldKey(entry))));
  const load = async (): Promise<void> => {
    try {
      const answer = await runCommand<HeldEntries>(COMMAND.heldEntries, { project });
      setEntries(answer.entries);
    } catch (error) {
      setFailure(failed(error));
    }
    setLoaded(true);
  };
  const toggle = (entry: HeldEntry, remove: boolean): void => {
    const next = new Set(removed());
    if (remove) next.add(heldKey(entry));
    else next.delete(heldKey(entry));
    setRemoved(next);
  };
  const save = (): Promise<Failure | null> => saveHeld(project, marked());
  return {
    entries,
    loaded,
    failure,
    removed,
    marked,
    load,
    toggle,
    setRemovedAll: setRemoved,
    save,
  };
}
export type HeldEdit = ReturnType<typeof createHeldEdit>;
