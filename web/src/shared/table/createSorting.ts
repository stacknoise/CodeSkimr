import { createMemo, createSignal } from "solid-js";
import { currentLanguage } from "../i18n/i18n";
import { sortedBy, type SortState } from "./sort";

/** The sort of a table and its rows in that order: the press on a head changes `sort` through
 * `setSort`, and `sorted` is `rows` in the order of the sort (the order of `rows` without one). */
export function createSorting<Row>(
  rows: () => readonly Row[],
  valueOf: (row: Row, column: string) => string | number | null,
) {
  const [sort, setSort] = createSignal<SortState | null>(null);
  const sorted = createMemo(() => sortedBy(rows(), sort(), valueOf, currentLanguage()));
  return { sort, setSort, sorted };
}
