import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { highlightChanges } from "../../shared/live/preference";
import { diffLines, type LineChanges } from "../../shared/live/lineDiff";
import { COMMAND } from "./consts";
import { failed, type Failure } from "./failure";
import type { SourceInfo } from "./types";

const [info, setInfo] = createSignal<SourceInfo | null>(null);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [loading, setLoading] = createSignal(false);

const [changes, setChanges] = createSignal<LineChanges | null>(null);
/** What the last scan did to the lines of the shown code (ADR 0275); `null` without a change. */
export const sourceChanges = changes;
/** Forgets the marks of the lines: the user left the screen or chose another symbol. */
export function clearSourceChanges(): void {
  setChanges(null);
}

/** Counts the reads; the answer of an earlier one is dropped. */
let generation = 0;

/** The source of the shown symbol, `null` while it is read or nothing is shown. */
export const sourceInfo = info;
/** Why the source could not be read. */
export const sourceError = failure;
/** Whether the source is being read. */
export const sourceLoading = loading;

/** Forgets the source: nothing is selected any more. */
export function clearSource(): void {
  generation += 1;
  setChanges(null);
  setInfo(null);
  setFailure(null);
  setLoading(false);
}

/** Reads the lines of the declaration of `symbol`; the old ones stay out of the way until the
 * new ones are there, so the column never shows the code of another symbol. */
export async function loadSource(project: number, symbol: number): Promise<void> {
  generation += 1;
  const mine = generation;
  setChanges(null);
  setInfo(null);
  setFailure(null);
  setLoading(true);
  try {
    const read = await runCommand<SourceInfo>(COMMAND.source, { project, symbol });
    if (mine === generation) {
      setInfo(read);
    }
  } catch (error) {
    if (mine === generation) {
      setFailure(failed(error));
    }
  } finally {
    if (mine === generation) {
      setLoading(false);
    }
  }
}

/** Reads the code of the shown symbol again because a scan ended, without clearing the column, and
 * marks the lines that differ from what was shown. The column keeps its place: the code only
 * changes where the text changed (ADR 0275). */
export async function refreshSource(project: number, symbol: number): Promise<void> {
  const shown = info();
  if (shown === null) {
    return;
  }
  const mine = generation;
  try {
    const read = await runCommand<SourceInfo>(COMMAND.source, { project, symbol });
    if (mine !== generation) {
      return;
    }
    const same = read.path === shown.path && read.available && shown.available;
    const diff = same && highlightChanges() ? diffLines(shown.lines, read.lines) : null;
    // A second signal of the same scan finds nothing new: the marks of the first one stay.
    if (diff !== null && diff.lines.size === 0 && diff.removedBefore.length === 0) {
      setInfo(read);
      return;
    }
    setChanges(diff);
    setInfo(read);
  } catch {
    // What is shown is still right for the user; the next scan or choice tries again.
  }
}
