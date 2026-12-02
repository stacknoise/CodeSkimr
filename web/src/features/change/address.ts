import { readQuery, writeQuery } from "../../shared/navigation/screenState";
import { SORT_DIRECTION, type SortDirection } from "../../shared/table/consts";
import type { SortState } from "../../shared/table/sort";
import { ADDRESS, ADDRESS_ON, ADDRESS_SORT_SEPARATOR, FILTER_ALL, TAB, TABS } from "./consts";
import { NO_FILTER, type ChangeFilter } from "./filter";
import type { Selection } from "./types";

type Tab = (typeof TAB)[keyof typeof TAB];

/** What the address of the screen holds: the question the user asked (ADR 0157). */
export interface ChangeAddress {
  tab: Tab;
  filter: ChangeFilter;
  picked: Selection;
  impactSort: SortState | null;
  compareSort: SortState | null;
}

/** The sort as the address writes it, `null` for no sort. */
export function sortText(sort: SortState | null): string | null {
  return sort === null ? null : `${sort.column}${ADDRESS_SORT_SEPARATOR}${sort.direction}`;
}

/** The sort of an address text; anything that is not a sort of a known direction is no sort. */
export function sortOf(text: string | null): SortState | null {
  const at = text?.lastIndexOf(ADDRESS_SORT_SEPARATOR);
  if (text === null || at === undefined || at <= 0) {
    return null;
  }
  const direction = text.slice(at + 1);
  const known = Object.values(SORT_DIRECTION).find((each) => each === direction);
  return known === undefined
    ? null
    : { column: text.slice(0, at), direction: known as SortDirection };
}

function scanOf(text: string | null): number | null {
  const value = Number(text);
  return text !== null && Number.isInteger(value) && value > 0 ? value : null;
}

/** The address as the screen starts with it: a part that is missing or not valid is the default. */
export function readChangeAddress(query: URLSearchParams = readQuery()): ChangeAddress {
  const tab = TABS.find((each) => each.id === query.get(ADDRESS.tab))?.id ?? TAB.impact;
  return {
    tab,
    filter: {
      query: query.get(ADDRESS.query) ?? NO_FILTER.query,
      cause: query.get(ADDRESS.cause) ?? FILTER_ALL,
      kind: query.get(ADDRESS.kind) ?? FILTER_ALL,
      onlyPublic: query.get(ADDRESS.onlyPublic) === ADDRESS_ON,
      onlyOpen: query.get(ADDRESS.onlyOpen) === ADDRESS_ON,
    },
    picked: { base: scanOf(query.get(ADDRESS.base)), target: scanOf(query.get(ADDRESS.target)) },
    impactSort: sortOf(query.get(ADDRESS.impactSort)),
    compareSort: sortOf(query.get(ADDRESS.compareSort)),
  };
}

function onText(on: boolean): string | null {
  return on ? ADDRESS_ON : null;
}

function asText(value: number | null): string | null {
  return value === null ? null : String(value);
}

function unlessAll(value: string): string | null {
  return value === FILTER_ALL ? null : value;
}

/** Writes the question into the address; what has its default is left out. */
export function writeChangeAddress(now: ChangeAddress): void {
  writeQuery({
    [ADDRESS.tab]: now.tab === TAB.impact ? null : now.tab,
    [ADDRESS.query]: now.filter.query,
    [ADDRESS.cause]: unlessAll(now.filter.cause),
    [ADDRESS.kind]: unlessAll(now.filter.kind),
    [ADDRESS.onlyPublic]: onText(now.filter.onlyPublic),
    [ADDRESS.onlyOpen]: onText(now.filter.onlyOpen),
    [ADDRESS.base]: asText(now.picked.base),
    [ADDRESS.target]: asText(now.picked.target),
    [ADDRESS.impactSort]: sortText(now.impactSort),
    [ADDRESS.compareSort]: sortText(now.compareSort),
  });
}

/** What the screen keeps of the view in the entry of the history: the row and the scrolls. */
export interface ChangeView {
  row: string | null;
  scrolls: Record<string, number>;
}
