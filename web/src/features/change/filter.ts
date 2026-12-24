import { createSignal } from "solid-js";
import { FILTER_ALL, RISK_LEVEL, VISIBILITY_PUBLIC } from "./consts";

/** What the filter needs to know about a row of either list. */
export interface RowFacts {
  /** What happened: `removed`, `changed`, `moved` or `added`. */
  cause: string;
  /** The kind of the symbol, as the index names it. */
  kind: string;
  /** The qualified name the search looks at. */
  name: string;
  visibility: string | null;
  /** How many usages are not touched; 0 for a row without a checklist. */
  open: number;
  /** Whether an older one of several target snapshots alone has the symbol; left out in the
   * view that does not know it (the server has filtered that list already). */
  between?: boolean;
  /** The snapshot the state of the symbol comes from (a snapshot id); `null` for a removed symbol,
   * left out in the view that does not know it. */
  from?: number | null;
  /** The level of attention of the symbol (ADR 0291); `null` without one, left out in the view that
   * does not know it. */
  risk?: string | null;
}

/** What the user chose in the filter row. */
export interface ChangeFilter {
  query: string;
  cause: string;
  kind: string;
  onlyPublic: boolean;
  onlyOpen: boolean;
  /** Only the symbols that an older one of several target snapshots has (ADR 0278). */
  inBetween: boolean;
  /** Only the symbols whose state comes from this one of the target snapshots (a snapshot id), the
   * choice of a point of the timeline (ADR 0278); `null` for no such choice. */
  from: number | null;
  /** Only the symbols of the highest level of attention (ADR 0291). */
  onlyHigh: boolean;
}

/** The filter that lets every row pass. */
export const NO_FILTER: ChangeFilter = {
  query: "",
  cause: FILTER_ALL,
  kind: FILTER_ALL,
  onlyPublic: false,
  onlyOpen: false,
  inBetween: false,
  from: null,
  onlyHigh: false,
};

const [filter, setFilter] = createSignal<ChangeFilter>(NO_FILTER);

/** The filter of the lists; both views share it. */
export const changeFilter = filter;
/** Changes some fields of the filter. */
export function patchFilter(change: Partial<ChangeFilter>): void {
  setFilter({ ...filter(), ...change });
}
/** Lets every row pass again. */
export function resetFilter(): void {
  setFilter(NO_FILTER);
}

/** Whether the filter holds back rows. `withOpen` says whether the view has the open places,
 * `withRisk` whether it has levels of attention. */
export function isFiltering(chosen: ChangeFilter, withOpen: boolean, withRisk = false): boolean {
  return (
    chosen.query.trim() !== NO_FILTER.query ||
    chosen.cause !== FILTER_ALL ||
    chosen.kind !== FILTER_ALL ||
    chosen.onlyPublic ||
    chosen.inBetween ||
    chosen.from !== null ||
    (withRisk && chosen.onlyHigh) ||
    (withOpen && chosen.onlyOpen)
  );
}

/** Whether a row passes the filter. The search looks for the typed text anywhere in the qualified
 * name, ignoring case; the open places only count in the view that has them (`withOpen`). */
export function passes(facts: RowFacts, chosen: ChangeFilter, withOpen: boolean): boolean {
  const query = chosen.query.trim().toLowerCase();
  return (
    (query === "" || facts.name.toLowerCase().includes(query)) &&
    (chosen.cause === FILTER_ALL || facts.cause === chosen.cause) &&
    (chosen.kind === FILTER_ALL || facts.kind === chosen.kind) &&
    (!chosen.onlyPublic || facts.visibility === VISIBILITY_PUBLIC) &&
    (!withOpen || !chosen.onlyOpen || facts.open > 0) &&
    (!chosen.inBetween || facts.between !== false) &&
    (chosen.from === null || facts.from === undefined || facts.from === chosen.from) &&
    (!chosen.onlyHigh || facts.risk === undefined || facts.risk === RISK_LEVEL.high)
  );
}

/** What `scans.impact` takes of the filter: only the fields that hold rows back, so the server
 * applies them before it cuts the lists (#826). */
export function filterInput(chosen: ChangeFilter): Record<string, string | boolean | number> {
  const name = chosen.query.trim();
  return {
    ...(name === "" ? {} : { name }),
    ...(chosen.cause === FILTER_ALL ? {} : { cause: chosen.cause }),
    ...(chosen.kind === FILTER_ALL ? {} : { kind: chosen.kind }),
    ...(chosen.onlyPublic ? { public_only: true } : {}),
    ...(chosen.onlyOpen ? { only_open: true } : {}),
    ...(chosen.inBetween ? { only_in_between: true } : {}),
    ...(chosen.from === null ? {} : { only_from: chosen.from }),
  };
}

/** The kinds the rows have, sorted, for the choice of the filter. */
export function kindsOf(rows: readonly RowFacts[]): string[] {
  return [...new Set(rows.map((row) => row.kind))].sort();
}
