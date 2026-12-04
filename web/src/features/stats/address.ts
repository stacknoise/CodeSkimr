import { readQuery, writeQuery } from "../../shared/navigation/screenState";
import { sortOf, sortText, type SortState } from "../../shared/table/sort";
import {
  ADDRESS,
  ADDRESS_ON,
  KINDS,
  KINDS_ALL,
  ORDER_CERTAIN,
  ORDERS,
  TAB,
  TABS,
  UNUSED_FILTERS,
} from "./consts";
import type { Kinds, Order, Tab, UnusedFilter } from "./types";

/** What the address of the screen holds: the question the user asked (ADR 0157). */
export interface StatsAddress {
  tab: Tab;
  tests: boolean;
  kinds: Kinds;
  language: string | null;
  order: Order;
  assessment: UnusedFilter | null;
  /** Whether the symbols of the exception list are hidden (the default). */
  hideLeftOut: boolean;
  sort: SortState | null;
}

/** The address as the screen starts with it: a part that is missing or not known is the default. */
export function readStatsAddress(query: URLSearchParams = readQuery()): StatsAddress {
  return {
    tab: TABS.find((each) => each.id === query.get(ADDRESS.tab))?.id ?? TAB.overview,
    tests: query.get(ADDRESS.tests) === ADDRESS_ON,
    kinds: KINDS.find((each) => each.id === query.get(ADDRESS.kinds))?.id ?? KINDS_ALL,
    language: query.get(ADDRESS.language),
    order: ORDERS.find((each) => each.id === query.get(ADDRESS.order))?.id ?? ORDER_CERTAIN,
    assessment: UNUSED_FILTERS.find((each) => each.id === query.get(ADDRESS.filter))?.id ?? null,
    hideLeftOut: query.get(ADDRESS.leftOut) !== ADDRESS_ON,
    sort: sortOf(query.get(ADDRESS.sort)),
  };
}

/** Writes the question into the address; what has its default is left out. */
export function writeStatsAddress(now: StatsAddress): void {
  writeQuery({
    [ADDRESS.tab]: now.tab === TAB.overview ? null : now.tab,
    [ADDRESS.tests]: now.tests ? ADDRESS_ON : null,
    [ADDRESS.kinds]: now.kinds === KINDS_ALL ? null : now.kinds,
    [ADDRESS.language]: now.language,
    [ADDRESS.order]: now.order === ORDER_CERTAIN ? null : now.order,
    [ADDRESS.filter]: now.assessment,
    [ADDRESS.leftOut]: now.hideLeftOut ? null : ADDRESS_ON,
    [ADDRESS.sort]: sortText(now.sort),
  });
}
