import { createEffect, createMemo, createSignal } from "solid-js";
import { currentLanguage } from "../i18n/i18n";
import { readQuery, writeQuery } from "../navigation/screenState";
import { sortedBy, sortOf, sortText, type SortState } from "./sort";

/** The sort of a table and its rows in that order: the press on a head changes `sort` through
 * `setSort`, and `sorted` is `rows` in the order of the sort (the order of `rows` without one).
 * With an `addressKey` the sort lives in that part of the query of the address, so that going back
 * finds the table sorted as the user left it (ADR 0157); each table of a screen needs its own key. */
export function createSorting<Row>(
  rows: () => readonly Row[],
  valueOf: (row: Row, column: string) => string | number | null,
  addressKey?: string,
) {
  const start = addressKey === undefined ? null : sortOf(readQuery().get(addressKey));
  const [sort, setSort] = createSignal<SortState | null>(start);
  if (addressKey !== undefined) {
    createEffect(() => writeQuery({ [addressKey]: sortText(sort()) }));
  }
  const sorted = createMemo(() => sortedBy(rows(), sort(), valueOf, currentLanguage()));
  return { sort, setSort, sorted };
}
