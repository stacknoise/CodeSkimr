import type { SortState } from "../../shared/table/sort";
import type { REACH_STATE } from "./consts";

/** How near the tests reach a symbol. */
export type ReachState = (typeof REACH_STATE)[keyof typeof REACH_STATE];

/** One callable of the list (`UntestedRowOut` of crates/app/src/ui_commands/test_reach.rs). */
export interface ReachRow {
  id: number;
  name: string;
  qualified_name: string;
  kind: string;
  path: string;
  language: string;
  visibility: string | null;
  usages: number;
  reach: ReachState;
  distance: number | null;
  checked: boolean;
}

/** The sums over the callables of production code. */
export interface ReachTotals {
  symbols: number;
  direct: number;
  indirect: number;
  not_reached: number;
  not_reached_public: number;
  tests: number;
}

/** The answer of `tests.untested`; `snapshot` is `null` before the first scan. */
export interface UntestedAnswer {
  snapshot: number | null;
  /** The project is too large for the count of the reach: every symbol shows as not reached. */
  not_counted: boolean;
  count_failed: boolean;
  totals: ReachTotals;
  matching: number;
  rows: ReachRow[];
}

/** A test that reaches a symbol. */
export interface ReachingTest {
  id: number;
  qualified_name: string;
  path: string;
  distance: number;
  checked: boolean;
  first_step: string | null;
}

/** The answer of `tests.for_symbol`. */
export interface ForSymbolAnswer {
  total: number;
  reach: ReachState;
  tests: ReachingTest[];
}

/** What the list is asked. */
export interface ReachFilters {
  filter: string;
  visibility: string;
  /** The language the list is cut to; `null` for all. */
  language: string | null;
  onlyChecked: boolean;
  /** The sort the server applies before it cuts the list; `null` for the most used first. */
  sort: SortState | null;
}
