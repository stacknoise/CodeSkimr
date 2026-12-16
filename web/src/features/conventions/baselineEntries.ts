import { createMemo, createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { COMMAND, ENTRY_KEY_SEPARATOR, ENTRY_STATE, type EntryState } from "./consts";
import { runConventionsCheck } from "./conventions";
import { createEntryList } from "./entryList";
import type { BaselineEdited, BaselineEntry } from "./types";

/** What names an entry: its rule, path and symbol. */
export const entryKey = (entry: { rule: string; path: string; symbol: string }): string =>
  [entry.rule, entry.path, entry.symbol].join(ENTRY_KEY_SEPARATOR);

/** What the server takes to name an entry: nothing but rule, path and symbol. */
type Named = { rule: string; path: string; symbol: string };
const named = ({ rule, path, symbol }: Named): Named => ({ rule, path, symbol });

/** The state of an entry from the last check, as the server read it when it listed the entries. */
export const stateOf = (entry: BaselineEntry): EntryState =>
  entry.done ? ENTRY_STATE.done : ENTRY_STATE.open;

/** The entries of the baseline of one project as the server lists them. */
const createBaselineList = (project: number) =>
  createEntryList<BaselineEntry>(COMMAND.baselineEntries, project);

/** The changes that are not saved yet: entries marked for removal and new notes. */
function createMarks() {
  const [removed, setRemoved] = createSignal<ReadonlySet<string>>(new Set<string>());
  const [notes, setNotes] = createSignal<ReadonlyMap<string, string>>(new Map<string, string>());
  const noteOf = (entry: BaselineEntry): string => notes().get(entryKey(entry)) ?? entry.note;
  const toggle = (entry: BaselineEntry, remove: boolean): void => {
    const next = new Set(removed());
    if (remove) next.add(entryKey(entry));
    else next.delete(entryKey(entry));
    setRemoved(next);
  };
  const setNote = (entry: BaselineEntry, note: string): void => {
    setNotes(new Map(notes()).set(entryKey(entry), note.trim()));
  };
  return { removed, setRemovedAll: setRemoved, noteOf, toggle, setNote };
}

/** The entries of the baseline of one project, with the changes that are not saved yet. Nothing is
 * written before `save` (ADR 0176). */
export function createBaselineEdit(project: number) {
  const list = createBaselineList(project);
  const marks = createMarks();
  const [busy, setBusy] = createSignal(false);
  const [saveFailure, setSaveFailure] = createSignal<Failure | null>(null);
  const changedNotes = createMemo(() =>
    list
      .entries()
      .filter(
        (entry) => marks.noteOf(entry) !== entry.note && !marks.removed().has(entryKey(entry)),
      ),
  );
  const save = async (): Promise<Failure | null> => {
    if (marks.removed().size + changedNotes().length === 0) return null;
    setBusy(true);
    setSaveFailure(null);
    const done = await write(project, {
      remove: list
        .entries()
        .filter((entry) => marks.removed().has(entryKey(entry)))
        .map(named),
      notes: changedNotes().map((entry) => ({ ...named(entry), note: marks.noteOf(entry) })),
    });
    setSaveFailure(done);
    if (done === null) await runConventionsCheck(project);
    setBusy(false);
    return done;
  };
  return { ...list, ...marks, changedNotes, busy, saveFailure, save };
}
export type BaselineEdit = ReturnType<typeof createBaselineEdit>;

/** Sends the changes to the server; the failure, or `null` if it worked. */
async function write(
  project: number,
  changes: { remove: Named[]; notes: (Named & { note: string })[] },
): Promise<Failure | null> {
  try {
    await runCommand<BaselineEdited>(COMMAND.baselineEdit, { project, ...changes });
    return null;
  } catch (error) {
    return failed(error);
  }
}
