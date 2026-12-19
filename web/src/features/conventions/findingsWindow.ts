import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import type { SortState } from "../../shared/table/sort";
import { failed, type Failure } from "../explorer/failure";
import { SORT_DIRECTION } from "../../shared/table/consts";
import { COMMAND, FINDINGS_WINDOW_SIZE, RULE_ALL, SEVERITY_ALL } from "./consts";
import type { FindingFilter } from "./order";
import type { Finding, FindingsWindow, Severity } from "./types";

/** What the table of findings asks the server for (ADR 0244). */
export interface FindingsQuestion {
  project: number;
  filter: FindingFilter;
  sort: SortState | null;
  /** Whether the findings of the baseline are listed too. */
  showKnown: boolean;
}

/** The findings the table holds: the windows asked for so far, and what the server said about all
 * of them. */
interface Loaded {
  rows: Finding[];
  shown: number;
  listed: number;
  rules: string[];
  severities: Severity[];
  nextOffset: number | null;
}

const NOTHING: Loaded = {
  rows: [],
  shown: 0,
  listed: 0,
  rules: [],
  severities: [],
  nextOffset: null,
};

const [loaded, setLoaded] = createSignal<Loaded>(NOTHING);
const [loading, setLoading] = createSignal(false);
const [failure, setFailure] = createSignal<Failure | null>(null);
/** Counts the questions: an answer to an older one than the last is dropped. */
let latest = 0;

/** The findings loaded for the question asked last. */
export const findingRows = (): readonly Finding[] => loaded().rows;
/** How many findings pass the filter, of all windows. */
export const findingsShown = (): number => loaded().shown;
/** How many findings the check lists. */
export const findingsListed = (): number => loaded().listed;
/** The codes of the rules that the listed findings hold. */
export const findingRules = (): readonly string[] => loaded().rules;
/** The severities that the listed findings hold. */
export const findingSeverities = (): readonly Severity[] => loaded().severities;
/** Whether another window waits on the server. */
export const hasMoreFindings = (): boolean => loaded().nextOffset !== null;
/** Whether a window is on its way. */
export const findingsLoading = loading;
/** Why the last question failed; `null` if it worked. */
export const findingsFailure = failure;

/** The input of `conventions.findings` for a question and the place of the window. */
function input(question: FindingsQuestion, offset: number): Record<string, unknown> {
  const { filter, sort } = question;
  return {
    project: question.project,
    text: filter.text,
    rule: filter.rule === RULE_ALL ? undefined : filter.rule,
    severity: filter.severity === SEVERITY_ALL ? undefined : filter.severity,
    language: filter.language ?? undefined,
    show_known: question.showKnown,
    sort: sort?.column,
    descending: sort === null ? undefined : sort.direction === SORT_DIRECTION.descending,
    offset,
    limit: FINDINGS_WINDOW_SIZE,
  };
}

/** Asks the server for the first window of a question and replaces what the table holds; a newer
 * question makes the answer to this one unwanted. */
export async function loadFindings(question: FindingsQuestion): Promise<void> {
  await ask(question, 0, false);
}

/** Asks for the window after the ones held and appends it. */
export async function loadMoreFindings(question: FindingsQuestion): Promise<void> {
  const next = loaded().nextOffset;
  if (next !== null) await ask(question, next, true);
}

/** Forgets the findings, when the check they belong to is gone. */
export function resetFindings(): void {
  latest += 1;
  setLoaded(NOTHING);
  setLoading(false);
  setFailure(null);
}

/** Whether the window holds the very findings that the table lists already. The table then keeps
 * its rows: new objects for the same findings would rebuild every row and fold open details. */
function sameFindings(held: readonly Finding[], fresh: readonly Finding[]): boolean {
  return JSON.stringify(held) === JSON.stringify(fresh);
}

/** The rows of the table after an answer: appended, kept as they are, or the new ones. */
function rowsAfter(held: Finding[], fresh: Finding[], append: boolean): Finding[] {
  if (append) return [...held, ...fresh];
  return sameFindings(held, fresh) ? held : fresh;
}

async function ask(question: FindingsQuestion, offset: number, append: boolean): Promise<void> {
  latest += 1;
  const mine = latest;
  setLoading(true);
  try {
    const window = await runCommand<FindingsWindow>(COMMAND.findings, input(question, offset));
    if (mine !== latest) return;
    const held = loaded().rows;
    setLoaded({
      rows: rowsAfter(held, window.findings, append),
      shown: window.shown,
      listed: window.listed,
      rules: window.rules,
      severities: window.severities,
      nextOffset: window.next_offset,
    });
    setFailure(null);
  } catch (error) {
    if (mine === latest) setFailure(failed(error));
  } finally {
    if (mine === latest) setLoading(false);
  }
}
