import {
  CAUSE,
  CAUSE_MOVED,
  CAUSE_PILL,
  LINE_KEY_SEPARATOR,
  MOVE_ARROW,
  REASON,
  BY_SHAPE_PILL,
  IN_BETWEEN_PILL,
  REASON_PILL,
  ROW_KEY,
  SIGN,
  STATUS,
  type PillSpec,
} from "./consts";
import type { RowFacts } from "./filter";
import { riskIndex, riskKey } from "./risk";
import type {
  BridgedUsageOut,
  ChangeAnswer,
  ImpactRow,
  MatchedOut,
  RiskOut,
  SymbolImpactOut,
  SymbolOut,
  UsageOut,
} from "./types";

/** The impact of a symbol of the base scan, found by its id and the cause. */
function impactOf(answer: ChangeAnswer, cause: string, base: SymbolOut): SymbolImpactOut | null {
  return (
    answer.impact?.items.find((one) => one.cause === cause && one.symbol.id === base.id) ?? null
  );
}

function removedRow(answer: ChangeAnswer, symbol: SymbolOut): ImpactRow {
  return {
    key: `${CAUSE.removed}:${symbol.id}`,
    cause: CAUSE.removed,
    symbol,
    reasons: [],
    narrowed: false,
    before: null,
    impact: impactOf(answer, CAUSE.removed, symbol),
  };
}

function changedRow(answer: ChangeAnswer, matched: MatchedOut): ImpactRow {
  return {
    key: `${CAUSE.changed}:${matched.target.id}`,
    cause: CAUSE.changed,
    symbol: matched.target,
    reasons: matched.reasons,
    narrowed: matched.narrowed,
    before: matched.base,
    impact: impactOf(answer, CAUSE.changed, matched.base),
    contentUsages: matched.usages ?? null,
  };
}

function movedRow(answer: ChangeAnswer, matched: MatchedOut): ImpactRow {
  return {
    key: `${CAUSE_MOVED}:${matched.target.id}`,
    cause: CAUSE_MOVED,
    symbol: matched.target,
    reasons: matched.reasons,
    narrowed: matched.narrowed,
    before: matched.base,
    impact:
      impactOf(answer, CAUSE.changed, matched.base) ?? impactOf(answer, CAUSE_MOVED, matched.base),
  };
}

function addedRow(symbol: SymbolOut): ImpactRow {
  return {
    key: `${CAUSE.added}:${symbol.id}`,
    cause: CAUSE.added,
    symbol,
    reasons: [],
    narrowed: false,
    before: null,
    impact: null,
  };
}

/** The rows of the table of the impact: the removed symbols first, then the changed and the moved
 * ones (those with a checklist before those without; a moved symbol that also changed in its
 * signature or visibility has a checklist), then the new ones. */
export function impactRows(answer: ChangeAnswer): ImpactRow[] {
  const changed = [
    ...answer.changed.items.map((matched) => changedRow(answer, matched)),
    ...answer.moved.items.map((matched) => movedRow(answer, matched)),
  ];
  const withChecklist = changed.filter((row) => row.impact !== null);
  const without = changed.filter((row) => row.impact === null);
  return [
    ...answer.removed.items.map((symbol) => removedRow(answer, symbol)),
    ...withChecklist,
    ...without,
    ...answer.added.items.map(addedRow),
  ];
}

/** The places that are not touched, split by how sure the index is that they use the symbol. */
export interface OpenCounts {
  certain: number;
  probable: number;
}

/** Splits the not touched places `open` into the sure ones and the `probable` ones. A probable
 * one is often only a hit by name, so it is not counted as open for sure (issue #978). The numbers
 * come from the server, which counts the usages the answer lists. */
export function splitOpen(open: number, probable: number): OpenCounts {
  return { certain: Math.max(open - probable, 0), probable };
}

/** The open places of one symbol, sure and probable apart. */
export function openOf(impact: SymbolImpactOut): OpenCounts {
  return splitOpen(impact.not_touched, impact.not_touched_probable ?? 0);
}

/** The open places over a bridge rule in the whole answer (apart from the figure of the others). */
export function openBridgedOfAnswer(answer: ChangeAnswer): number {
  return answer.summary.usages_not_touched_bridged ?? 0;
}

/** The open places of the whole answer (the figure over the table). */
export function openOfAnswer(answer: ChangeAnswer): OpenCounts {
  const { usages_not_touched: open, usages_not_touched_probable: probable } = answer.summary;
  return splitOpen(open ?? 0, probable ?? 0);
}

/** The places that are open over a bridge rule, apart from the sure and the probable ones. */
export function openBridged(impact: SymbolImpactOut): number {
  return impact.not_touched_bridged ?? 0;
}

/** How many usages of the row are not touched: the places that are still to check, those found by
 * the scan and those a bridge rule declares. */
export function openCount(row: ImpactRow): number {
  return row.impact === null ? 0 : row.impact.not_touched + openBridged(row.impact);
}

/** What the filter looks at in a row of the impact. */
export function factsOf(row: ImpactRow): RowFacts {
  return {
    cause: row.cause,
    kind: row.symbol.kind,
    name: row.symbol.qualified_name,
    visibility: row.symbol.visibility,
    open: openCount(row),
  };
}

/** The row the selection falls on when nothing is selected or the selected one is gone: the first
 * with places still open, otherwise the first. */
export function firstToSelect(rows: readonly ImpactRow[]): ImpactRow | undefined {
  return rows.find((row) => openCount(row) > 0) ?? rows[0];
}

/** How many symbols the difference holds in all lists together, listed or not. */
export function answerTotal(answer: ChangeAnswer): number {
  return answer.added.total + answer.changed.total + answer.removed.total + answer.moved.total;
}

/** The usages of all rows that the answer lists. */
function allUsages(answer: ChangeAnswer): UsageOut[] {
  return (answer.impact?.items ?? []).flatMap((one) => one.usages.items);
}

/** How many different files hold a listed usage. */
export function affectedFiles(answer: ChangeAnswer): number {
  return new Set(allUsages(answer).map((usage) => usage.path)).size;
}

/** The numbers of the symbols of a difference: new, changed, removed. */
export interface SymbolCounts {
  added: number;
  changed: number;
  removed: number;
}

/** How many symbols the difference adds, changes and removes. */
export function symbolCounts(answer: ChangeAnswer): SymbolCounts {
  return {
    added: answer.added.total,
    changed: answer.changed.total,
    removed: answer.removed.total,
  };
}

/** How many of the changed symbols changed for a reason. */
export function reasonCount(answer: ChangeAnswer, reason: string): number {
  return answer.changed.items.filter((matched) => matched.reasons.includes(reason)).length;
}

/** A line of the picture of a changed signature: its sign and its text. */
export interface DiffLine {
  sign: string;
  text: string;
  /** The file the code belongs to; its extension tells the language for the colours. */
  path: string;
}

/** The text a symbol is shown with: its signature, or its name if it has none. */
function signatureOf(symbol: SymbolOut): string {
  return symbol.signature ?? symbol.qualified_name;
}

/** The lines that show what changed: the old and the new signature, the old and the new
 * visibility, or one line for a symbol that is gone or new. A change of the content alone has
 * none. */
export function diffLines(row: ImpactRow): DiffLine[] {
  if (row.cause === CAUSE.removed) {
    return [{ sign: SIGN.before, text: signatureOf(row.symbol), path: row.symbol.path }];
  }
  if (row.cause === CAUSE.added) {
    return [{ sign: SIGN.after, text: signatureOf(row.symbol), path: row.symbol.path }];
  }
  const before = row.before;
  const lines: DiffLine[] = [];
  if (before !== null && row.reasons.includes(REASON.signature)) {
    lines.push({ sign: SIGN.before, text: signatureOf(before), path: before.path });
    lines.push({ sign: SIGN.after, text: signatureOf(row.symbol), path: row.symbol.path });
  }
  const wasVisible = before?.visibility ?? null;
  if (wasVisible !== null && row.reasons.includes(REASON.visibility)) {
    lines.push({ sign: SIGN.before, text: wasVisible, path: row.symbol.path });
    lines.push({
      sign: SIGN.after,
      text: row.symbol.visibility ?? wasVisible,
      path: row.symbol.path,
    });
  }
  return lines;
}

/** The bridged uses the panel lists; `onlyOpen` leaves out the ones that were adapted. */
export function bridgedUses(impact: SymbolImpactOut, onlyOpen: boolean): BridgedUsageOut[] {
  const all = impact.bridged?.items ?? [];
  return onlyOpen ? all.filter((use) => use.status === STATUS.notTouched) : all;
}

/** The usages of one holder in one line of a file, shown as one row: the places that are the same
 * to the reader (a line that uses the symbol twice or three times). */
export interface UsageLine {
  /** The first usage of the line; it tells the line, the holder, the confidence and the status. */
  usage: UsageOut;
  /** How many usages the line holds. */
  count: number;
  /** The columns of the usages, in the order the answer has them. */
  columns: number[];
}

/** Usages of one file, in the order the answer has them. */
export interface UsageGroup {
  path: string;
  /** How many usages (places, not lines) are still open. */
  open: number;
  /** The usages as rows: one for each line and holder, with how often it is used there. */
  lines: UsageLine[];
}

/** What makes two usages one row: the same line, the same holder, the same confidence and the same
 * status. A different status or confidence stays its own row, so no open place is hidden. */
function lineKey(usage: UsageOut): string {
  return [usage.line, usage.from.id, usage.confidence, usage.status].join(LINE_KEY_SEPARATOR);
}

/** Groups usages by file and the usages of one line into one row; `onlyOpen` leaves out the ones
 * that were adapted. The count of open places stays the count of usages. */
export function groupUsages(usages: readonly UsageOut[], onlyOpen: boolean): UsageGroup[] {
  const groups = new Map<string, UsageGroup>();
  const lines = new Map<string, UsageLine>();
  for (const usage of usages) {
    if (onlyOpen && usage.status !== STATUS.notTouched) {
      continue;
    }
    const group = groups.get(usage.path) ?? { path: usage.path, open: 0, lines: [] };
    group.open += usage.status === STATUS.notTouched ? 1 : 0;
    const key = `${usage.path}${LINE_KEY_SEPARATOR}${lineKey(usage)}`;
    const line = lines.get(key);
    if (line === undefined) {
      const created = { usage, count: 1, columns: [usage.column] };
      lines.set(key, created);
      group.lines.push(created);
    } else {
      line.count += 1;
      line.columns.push(usage.column);
    }
    groups.set(usage.path, group);
  }
  return [...groups.values()];
}

/** One row of the list of the comparison: the pills that say what happened, the symbol and where
 * it lives. */
export interface CompareRow {
  key: string;
  pills: PillSpec[];
  name: string;
  kind: string;
  signature: string | null;
  /** The file of the symbol, for the colours of its signature. */
  path: string;
  where: string;
  /** The snapshot the state of the symbol comes from (a snapshot id); `null` for a removed one. */
  from: number | null;
  /** What the filter looks at. */
  facts: RowFacts;
  /** The level of attention and why; `null` if the server sent none (ADR 0291). */
  risk: RiskOut | null;
}

function reasonPills(reasons: readonly string[]): PillSpec[] {
  return reasons.flatMap((reason) => REASON_PILL[reason] ?? []);
}

/** The pill of a symbol that was only in between, as a list of at most one (ADR 0278). */
function betweenPill(symbol: SymbolOut, between: ReadonlySet<string>): PillSpec[] {
  return between.has(symbol.qualified_name) ? [IN_BETWEEN_PILL] : [];
}

/** The pill for what happened to a symbol, as a list of at most one. */
function causePill(cause: string): PillSpec[] {
  const pill = CAUSE_PILL[cause];
  return pill === undefined ? [] : [pill];
}

/** The pills that name a row of the impact: the reasons of a change, or what else happened. */
export function pillsOf(row: ImpactRow): PillSpec[] {
  return row.cause === CAUSE.changed
    ? reasonPills(row.reasons)
    : [...causePill(row.cause), ...reasonPills(row.reasons)];
}

type PlainCause = typeof CAUSE.removed | typeof CAUSE.added;
type MatchedCause = typeof CAUSE.changed | typeof CAUSE_MOVED;

/** Where the symbols of an answer of several target snapshots come from (ADR 0278). */
interface Origin {
  /** The names of the symbols only an older target snapshot has. */
  between: ReadonlySet<string>;
  /** For those, the snapshot they come from. */
  names: Readonly<Record<string, number>>;
  /** The newest target snapshot: the state of every other symbol comes from it. */
  newest: number;
  /** The levels of attention by the key of the row. */
  risks: ReadonlyMap<string, RiskOut>;
}

/** The snapshot the target state of a symbol comes from, `null` for a removed symbol. */
function fromOf(origin: Origin, cause: string, symbol: SymbolOut): number | null {
  return cause === CAUSE.removed ? null : (origin.names[symbol.qualified_name] ?? origin.newest);
}

/** What the filter looks at in a row of the comparison; it has no checklist, so no open places. */
function compareFacts(
  cause: string,
  symbol: SymbolOut,
  origin: Origin,
  risk: RiskOut | null,
): RowFacts {
  return {
    cause,
    kind: symbol.kind,
    name: symbol.qualified_name,
    visibility: symbol.visibility,
    open: 0,
    between: origin.between.has(symbol.qualified_name),
    from: fromOf(origin, cause, symbol),
    risk: risk?.level ?? null,
  };
}

function plainRow(cause: PlainCause, symbol: SymbolOut, origin: Origin): CompareRow {
  const risk = origin.risks.get(riskKey(cause, symbol.id)) ?? null;
  return {
    key: `${cause}:${symbol.id}`,
    pills: [...causePill(cause), ...betweenPill(symbol, origin.between)],
    name: symbol.qualified_name,
    kind: symbol.kind,
    signature: symbol.signature,
    path: symbol.path,
    where: symbol.path,
    from: fromOf(origin, cause, symbol),
    facts: compareFacts(cause, symbol, origin, risk),
    risk,
  };
}

function matchedRow(kind: MatchedCause, matched: MatchedOut, origin: Origin): CompareRow {
  const moved = kind === CAUSE_MOVED;
  const risk = origin.risks.get(riskKey(kind, matched.target.id)) ?? null;
  return {
    key: `${kind}:${matched.target.id}`,
    pills: [
      ...(moved ? causePill(CAUSE_MOVED) : []),
      ...(matched.by_shape ? [BY_SHAPE_PILL] : []),
      ...reasonPills(matched.reasons),
      ...betweenPill(matched.target, origin.between),
    ],
    name: matched.target.qualified_name,
    kind: matched.target.kind,
    signature: matched.target.signature,
    path: matched.target.path,
    where: moved ? `${matched.base.path}${MOVE_ARROW}${matched.target.path}` : matched.target.path,
    from: fromOf(origin, kind, matched.target),
    facts: compareFacts(kind, matched.target, origin, risk),
    risk,
  };
}

/** The rows of the list of the comparison, in the order of the mock: removed, changed, moved, new. */
export function compareRows(answer: ChangeAnswer): CompareRow[] {
  const origin: Origin = {
    between: new Set(answer.in_between ?? []),
    names: answer.in_between_from ?? {},
    newest: answer.target.snapshot,
    risks: riskIndex(answer),
  };
  return [
    ...answer.removed.items.map((symbol) => plainRow(CAUSE.removed, symbol, origin)),
    ...answer.changed.items.map((matched) => matchedRow(CAUSE.changed, matched, origin)),
    ...answer.moved.items.map((matched) => matchedRow(CAUSE_MOVED, matched, origin)),
    ...answer.added.items.map((symbol) => plainRow(CAUSE.added, symbol, origin)),
  ];
}

/** The row that a key of the table selects, counted from the row that is selected now: the arrows
 * move by one and stop at the ends, Home and End go to the ends. `null` for any other key. */
export function nextRow(key: string, index: number, count: number): number | null {
  const last = count - 1;
  const moves: Record<string, number> = {
    [ROW_KEY.next]: Math.min(index + 1, last),
    [ROW_KEY.previous]: Math.max(index - 1, 0),
    [ROW_KEY.first]: 0,
    [ROW_KEY.last]: last,
  };
  return count === 0 ? null : (moves[key] ?? null);
}
