import { readQuery, writeQuery } from "../../shared/navigation/screenState";
import { TAB, TAB_KEY, type Tab } from "./consts";

/** The tab of the address; a part that is missing or not known is the first tab (ADR 0157). */
export function readBridgesTab(query: URLSearchParams = readQuery()): Tab {
  const wanted = query.get(TAB_KEY);
  return [TAB.links, TAB.diagram].find((tab) => tab === wanted) ?? TAB.rules;
}

/** Whether the address names a tab at all. */
export function hasBridgesTab(query: URLSearchParams = readQuery()): boolean {
  return query.has(TAB_KEY);
}

/** Writes the tab into the address; the first tab is the default and is left out. */
export function writeBridgesTab(tab: Tab): void {
  writeQuery({ [TAB_KEY]: tab === TAB.rules ? null : tab });
}
