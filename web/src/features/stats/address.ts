import { readQuery, writeQuery } from "../../shared/navigation/screenState";
import { sortOf, sortText, type SortState } from "../../shared/table/sort";
import {
  ADDRESS,
  CC_MIN_DEFAULT,
  CC_MINS,
  CC_WINDOW_DEFAULT,
  CC_WINDOWS,
  HOT_VIEW,
  HOT_WINDOW_DEFAULT,
  HOT_WINDOWS,
  ADDRESS_ON,
  KINDS,
  KINDS_ALL,
  ORDER_CERTAIN,
  ORDERS,
  TAB,
  TABS,
  UNUSED_FILTERS,
} from "./consts";
import type { HotView, Kinds, Order, Tab, UnusedFilter } from "./types";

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
  /** The number of scans the hotspots count the changes over. */
  hotWindow: number;
  hotView: HotView;
  /** The number of scans the change coupling reads (ADR 0220). */
  ccWindow: number;
  /** The shared scans a pair needs at least. */
  ccMin: number;
  /** Only the pairs without a dependency in the code. */
  ccHidden: boolean;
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
    hotWindow:
      HOT_WINDOWS.find((each) => String(each) === query.get(ADDRESS.window)) ?? HOT_WINDOW_DEFAULT,
    hotView: query.get(ADDRESS.view) === HOT_VIEW.table ? HOT_VIEW.table : HOT_VIEW.map,
    ccWindow:
      CC_WINDOWS.find((each) => String(each) === query.get(ADDRESS.ccWindow)) ?? CC_WINDOW_DEFAULT,
    ccMin: CC_MINS.find((each) => String(each) === query.get(ADDRESS.ccMin)) ?? CC_MIN_DEFAULT,
    ccHidden: query.get(ADDRESS.ccHidden) === ADDRESS_ON,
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
    [ADDRESS.window]: now.hotWindow === HOT_WINDOW_DEFAULT ? null : String(now.hotWindow),
    [ADDRESS.view]: now.hotView === HOT_VIEW.map ? null : now.hotView,
    [ADDRESS.ccWindow]: now.ccWindow === CC_WINDOW_DEFAULT ? null : String(now.ccWindow),
    [ADDRESS.ccMin]: now.ccMin === CC_MIN_DEFAULT ? null : String(now.ccMin),
    [ADDRESS.ccHidden]: now.ccHidden ? ADDRESS_ON : null,
  });
}
