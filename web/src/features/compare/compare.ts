import { createSignal } from "solid-js";
import { COMPARE_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { runCommand } from "../../shared/api/commands";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { projects } from "../projects/projects";
import { failed, type Failure } from "../explorer/failure";
import { openSearchToPick } from "../search/search";
import { tooMany } from "../../shared/live/changes";
import { TOO_MANY } from "../../shared/live/consts";
import { createMarks } from "../../shared/live/marks";
import { highlightChanges } from "../../shared/live/preference";
import { compareMarks as changesBetween, lineTotal } from "./liveCompare";
import { isSymbol, type CompareAddress } from "./address";
import { COMMAND } from "./consts";
import type { CompareAnswer, CompareSide, SideRef } from "./types";

interface Sides {
  left: SideRef;
  right: SideRef;
}

const [sides, setSides] = createSignal<Sides | null>(null);
const [result, setResult] = createSignal<CompareAnswer | null>(null);
const [busy, setBusy] = createSignal(false);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [ignore, setIgnore] = createSignal(false);
const [marks, setMarks] = createSignal(true);
const [sidesSnapshot, setSidesSnapshot] = createSignal<number | null>(null);

/** Counts the comparisons started; the answer of an earlier one is dropped. */
let sequence = 0;

/** The two sides that are compared, `null` until a comparison was asked for. */
export const comparedSides = sides;
/** The answer of the last comparison, `null` while there is none. */
export const comparison = result;
/** Whether a comparison is being read. */
export const comparing = busy;
/** Why the last comparison failed, `null` if it did not. */
export const comparisonFailure = failure;
/** Whether lines that differ only in white space count as equal. */
export const ignoreWhiteSpace = ignore;

/** The newest snapshot when the sides were chosen: the ids of symbols are only valid for it, so the
 * address names this one, not the snapshot that is newest later (ADR 0157). */
export const sidesSnapshotId = sidesSnapshot;

/** Whether the differences are marked in colour (the other view shows plain code). */
export const marksShown = marks;
/** Turns the colours of the differences on or off. */
export const setMarksShown = setMarks;

/** The id of the newest snapshot of the active project, `null` while it is not known: the id of a
 * symbol in the address is only valid for it (ADR 0157). */
export function newestSnapshot(): number | null {
  return projects().find((row) => row.id === activeProject())?.scan?.snapshot ?? null;
}

/** What the last scan did to the comparison that is shown; it goes with the screen (ADR 0275). */
export const liveMarks = createMarks();

/** The marks of the new answer against the one shown; none when there are too many. */
function showChanges(before: CompareAnswer | null, after: CompareAnswer): void {
  if (before === null || !highlightChanges()) {
    return;
  }
  const marks = changesBetween(before, after);
  if (marks.size === 0) {
    return; // A second signal of the same scan finds nothing new: the marks stay.
  }
  liveMarks.replace(tooMany(marks, lineTotal(after), TOO_MANY) ? new Map() : marks);
}

/** Reads the comparison of the two sides again. A `quiet` read keeps the answer on the screen
 * until the new one is there and marks what differs; a failed quiet read changes nothing. */
async function load(quiet = false): Promise<void> {
  const project = activeProject();
  const wanted = sides();
  sequence += 1;
  const mine = sequence;
  if (project === null || wanted === null) {
    return;
  }
  const before = result();
  setBusy(!quiet);
  setFailure(null);
  try {
    const answer = await runCommand<CompareAnswer>(COMMAND.compare, {
      project,
      left: wanted.left,
      right: wanted.right,
      ignore_whitespace: ignore(),
    });
    if (mine === sequence) {
      setResult(answer);
      if (quiet) {
        showChanges(before, answer);
      }
    }
  } catch (error) {
    if (mine === sequence && !quiet) {
      setResult(null);
      setFailure(failed(error));
    }
  } finally {
    if (mine === sequence) {
      setBusy(false);
    }
  }
}

/** What `explorer.locate` answers: the symbol of the newest scan with this qualified name. */
interface Located {
  symbol: { id: number } | null;
}

/** The side as the newest scan has it. A place stays as it is; a symbol has a new id when its file
 * was edited (ADR 0086), so it is looked up by the name it was shown under. `null` when the newest
 * scan does not have it. */
async function resolved(
  project: number,
  side: SideRef,
  shown: CompareSide,
): Promise<SideRef | null> {
  if (!isSymbol(side) || shown.name === null) {
    return side;
  }
  const found = await runCommand<Located>(COMMAND.locate, { project, name: shown.name });
  return found.symbol === null ? null : { symbol: found.symbol.id };
}

/** Reads the shown comparison again because a scan ended while the screen is open. Symbols that
 * the scan gave new ids are followed by name; a comparison with a symbol that the scan removed
 * stays as it was shown (ADR 0275). */
export async function refreshComparison(project: number): Promise<void> {
  const current = sides();
  const shown = result();
  if (current === null || shown === null) {
    return;
  }
  try {
    const left = await resolved(project, current.left, shown.left);
    const right = await resolved(project, current.right, shown.right);
    if (left !== null && right !== null && sides() === current) {
      setSides({ left, right });
      setSidesSnapshot(newestSnapshot());
      await load(true);
    }
  } catch {
    // What is shown is still right for the user; the next scan tries again.
  }
}

/** Shows the comparison of two sides: two symbols, or a symbol and a place of a finding. */
export function showComparison(left: SideRef, right: SideRef): void {
  liveMarks.clear();
  setSides({ left, right });
  setSidesSnapshot(newestSnapshot());
  setResult(null);
  void load();
  navigate(COMPARE_ROUTE.path);
}

/** Puts the left side on the right and the right side on the left. */
export function swapSides(): void {
  const current = sides();
  if (current !== null) {
    setSides({ left: current.right, right: current.left });
    void load();
  }
}

/** Turns the white space of the lines on or off for the comparison. */
export function setIgnoreWhiteSpace(on: boolean): void {
  setIgnore(on);
  void load();
}

/** Opens the search to pick the symbol that is compared with `symbol`, then shows the comparison. */
export function pickSecond(symbol: { id: number; name: string }): void {
  openSearchToPick({
    title: t(I18N_KEYS.SYMBOLCOMPARE_PICK_TITLE, { name: symbol.name }),
    onPick: (hit) => showComparison({ symbol: symbol.id }, { symbol: hit.id }),
  });
}

/** Opens the search to replace the right side of the shown comparison. */
export function chooseOther(): void {
  const current = sides();
  const shown = result();
  if (current !== null && shown !== null) {
    const { left } = current;
    openSearchToPick({
      title: t(I18N_KEYS.SYMBOLCOMPARE_PICK_TITLE, { name: shown.left.name ?? shown.left.path }),
      onPick: (hit) => showComparison(left, { symbol: hit.id }),
    });
  }
}

/** Takes the question from the address. Returns `false` while it must wait for the newest snapshot
 * (the symbols of the address are only valid for the snapshot they were read from; after a scan
 * the comparison is dropped); `true` once the address is taken or dropped. */
export function applyAddress(address: CompareAddress, newest: number | null): boolean {
  const { left, right } = address;
  if (left === null || right === null) {
    return true;
  }
  const symbols = isSymbol(left) || isSymbol(right);
  if (symbols && newest === null) {
    return false;
  }
  if (symbols && address.snapshot !== newest) {
    return true;
  }
  const changed = JSON.stringify(sides()) !== JSON.stringify({ left, right });
  const reread = changed || ignore() !== address.ignoreWhiteSpace;
  setSides({ left, right });
  setSidesSnapshot(address.snapshot);
  setIgnore(address.ignoreWhiteSpace);
  setMarks(address.marks);
  if (reread) {
    setResult(null);
    void load();
  }
  return true;
}
