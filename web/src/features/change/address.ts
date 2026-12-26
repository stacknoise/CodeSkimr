import { readQuery, writeQuery } from "../../shared/navigation/screenState";
import { sortOf, sortText, type SortState } from "../../shared/table/sort";
import { ADDRESS, ADDRESS_ON, FILTER_ALL, MORE_SEPARATOR, TAB, TABS } from "./consts";
import { NO_FILTER, type ChangeFilter } from "./filter";
import type { Selection } from "./types";

type Tab = (typeof TAB)[keyof typeof TAB];

/** What the address of the screen holds: the question the user asked (ADR 0157). */
export interface ChangeAddress {
  /** The project the pair was chosen for; `null` for an address without one. */
  project: number | null;
  tab: Tab;
  filter: ChangeFilter;
  picked: Selection;
  impactSort: SortState | null;
  compareSort: SortState | null;
}

function scanOf(text: string | null): number | null {
  const value = Number(text);
  return text !== null && Number.isInteger(value) && value > 0 ? value : null;
}

/** The further scans of a target made of several snapshots, as the address lists them. */
function moreOf(text: string | null): number[] {
  return (text ?? "").split(MORE_SEPARATOR).flatMap((part) => scanOf(part) ?? []);
}

function moreIn(text: string | null): { more?: number[] } {
  const more = moreOf(text);
  return more.length === 0 ? {} : { more };
}

/** The address as the screen starts with it: a part that is missing or not valid is the default. */
export function readChangeAddress(query: URLSearchParams = readQuery()): ChangeAddress {
  const tab = TABS.find((each) => each.id === query.get(ADDRESS.tab))?.id ?? TAB.impact;
  return {
    project: scanOf(query.get(ADDRESS.project)),
    tab,
    filter: {
      query: query.get(ADDRESS.query) ?? NO_FILTER.query,
      cause: query.get(ADDRESS.cause) ?? FILTER_ALL,
      kind: query.get(ADDRESS.kind) ?? FILTER_ALL,
      onlyPublic: query.get(ADDRESS.onlyPublic) === ADDRESS_ON,
      onlyOpen: query.get(ADDRESS.onlyOpen) === ADDRESS_ON,
      inBetween: query.get(ADDRESS.inBetween) === ADDRESS_ON,
      from: scanOf(query.get(ADDRESS.from)),
      onlyHigh: query.get(ADDRESS.onlyHigh) === ADDRESS_ON,
    },
    picked: {
      base: scanOf(query.get(ADDRESS.base)),
      target: scanOf(query.get(ADDRESS.target)),
      ...moreIn(query.get(ADDRESS.more)),
    },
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
    [ADDRESS.project]: asText(now.project),
    [ADDRESS.tab]: now.tab === TAB.impact ? null : now.tab,
    [ADDRESS.query]: now.filter.query,
    [ADDRESS.cause]: unlessAll(now.filter.cause),
    [ADDRESS.kind]: unlessAll(now.filter.kind),
    [ADDRESS.onlyPublic]: onText(now.filter.onlyPublic),
    [ADDRESS.onlyOpen]: onText(now.filter.onlyOpen),
    [ADDRESS.inBetween]: onText(now.filter.inBetween),
    [ADDRESS.from]: asText(now.filter.from),
    [ADDRESS.onlyHigh]: onText(now.filter.onlyHigh),
    [ADDRESS.base]: asText(now.picked.base),
    [ADDRESS.target]: asText(now.picked.target),
    [ADDRESS.more]:
      (now.picked.more ?? []).length === 0 ? null : (now.picked.more ?? []).join(MORE_SEPARATOR),
    [ADDRESS.impactSort]: sortText(now.impactSort),
    [ADDRESS.compareSort]: sortText(now.compareSort),
  });
}

/** What the screen keeps of the view in the entry of the history: the row and the scrolls. */
export interface ChangeView {
  row: string | null;
  scrolls: Record<string, number>;
}
