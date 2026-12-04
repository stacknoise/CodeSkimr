import { createMemo, createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { COMMAND, ENTRY_KEY_SEPARATOR, ENTRY_STATE, type EntryState } from "./consts";
import { runConventionsCheck } from "./conventions";
import type {
  BaselineEdited,
  BaselineEntries,
  BaselineEntry,
  ConventionsOut,
  Finding,
} from "./types";

/** What names an entry: its rule, path and symbol. */
export const entryKey = (entry: { rule: string; path: string; symbol: string }): string =>
  [entry.rule, entry.path, entry.symbol].join(ENTRY_KEY_SEPARATOR);

/** What the server takes to name an entry: nothing but rule, path and symbol. */
type Named = { rule: string; path: string; symbol: string };
const named = ({ rule, path, symbol }: Named): Named => ({ rule, path, symbol });

/** Whether a finding of the last check matches the entry: then the finding is still there. */
export function findingOf(answer: ConventionsOut, entry: BaselineEntry): Finding | undefined {
  const key = entryKey(entry);
  return answer.findings.find(
    (finding) =>
      finding.known === true &&
      entryKey({ rule: finding.code, path: finding.path, symbol: finding.symbol }) === key,
  );
}

/** The state of an entry from the last check. */
export const stateOf = (answer: ConventionsOut, entry: BaselineEntry): EntryState =>
  findingOf(answer, entry) === undefined ? ENTRY_STATE.done : ENTRY_STATE.open;

/** Whether an entry passes the filters: state, rule and a text in symbol, path or note. */
export function passes(
  entry: BaselineEntry,
  state: EntryState,
  rule: string,
  text: string,
  entryState: EntryState,
): boolean {
  const needle = text.trim().toLowerCase();
  const hay = [entry.symbol, entry.path, entry.note].join(ENTRY_KEY_SEPARATOR).toLowerCase();
  return (
    (state === ENTRY_STATE.all || state === entryState) &&
    (rule === "" || rule === entry.rule) &&
    hay.includes(needle)
  );
}

/** The entries of the baseline of one project as the server lists them. */
function createEntryList(project: number) {
  const [entries, setEntries] = createSignal<readonly BaselineEntry[]>([]);
  const [loaded, setLoaded] = createSignal(false);
  const [failure, setFailure] = createSignal<Failure | null>(null);
  const load = async (): Promise<void> => {
    try {
      const answer = await runCommand<BaselineEntries>(COMMAND.baselineEntries, { project });
      setEntries(answer.entries);
    } catch (error) {
      setFailure(failed(error));
    }
    setLoaded(true);
  };
  return { entries, loaded, failure, load };
}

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
  const list = createEntryList(project);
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
  const save = async (): Promise<boolean> => {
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
    return done === null;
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
