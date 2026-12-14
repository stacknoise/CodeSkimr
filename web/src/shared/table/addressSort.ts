import { createEffect, createSignal } from "solid-js";
import { readQuery, writeQuery } from "../navigation/screenState";
import { SORT_ADDRESS_PREFIX, SORT_ADDRESS_NONE } from "./consts";
import { sortOf, sortText, type SortState } from "./sort";

/** The name of the part of the query that holds the sort of the table with this key. */
export function sortAddressName(tableKey: string): string {
  return SORT_ADDRESS_PREFIX + tableKey;
}

/** The sort of a table as the address names it: the sort in the query, `null` for a sort that the
 * user cleared, and `fallback` when the query says nothing about this table. */
export function readSortAddress(tableKey: string, fallback: SortState | null): SortState | null {
  const text = readQuery().get(sortAddressName(tableKey));
  if (text === null) {
    return fallback;
  }
  return text === SORT_ADDRESS_NONE ? null : sortOf(text);
}

/** The text that the address holds for a sort: nothing for the default, a marker for a cleared sort
 * when the default is a sort, else the sort. */
export function sortAddressText(sort: SortState | null, fallback: SortState | null): string | null {
  const text = sortText(sort);
  if (text === sortText(fallback)) {
    return null;
  }
  return text ?? SORT_ADDRESS_NONE;
}

/** Binds a sort that lives in a signal outside the screen (a module signal) to the query of the
 * address (ADR 0157). Call it in the body of the component of the table: the sort then starts
 * with the one of the address, or with `fallback` when the address names none, and every change
 * is written back without a new entry of the history. So going back finds the table sorted as the
 * user left it, and a table that is opened fresh never shows the sort of an earlier visit. Each
 * table of a screen needs its own `tableKey`. */
export function bindSortToAddress(
  tableKey: string,
  sort: () => SortState | null,
  setSort: (next: SortState | null) => void,
  fallback: SortState | null = null,
): void {
  setSort(readSortAddress(tableKey, fallback));
  createEffect(() => {
    writeQuery({ [sortAddressName(tableKey)]: sortAddressText(sort(), fallback) });
  });
}

/** A sort that lives in the query of the address (ADR 0157): the signal of a table that keeps
 * its sort itself, with the same rules as `bindSortToAddress`. */
export function createAddressSort(tableKey: string, fallback: SortState | null = null) {
  const [sort, setSort] = createSignal<SortState | null>(fallback);
  bindSortToAddress(tableKey, sort, setSort, fallback);
  return [sort, setSort] as const;
}
