import { readQuery, writeQuery } from "../../shared/navigation/screenState";
import { TAB, TAB_KEY } from "./consts";

/** The tab of the address; a part that is missing or not known is the first tab (ADR 0157). */
export function readBridgesTab(
  query: URLSearchParams = readQuery(),
): (typeof TAB)[keyof typeof TAB] {
  return query.get(TAB_KEY) === TAB.links ? TAB.links : TAB.rules;
}

/** Writes the tab into the address; the first tab is the default and is left out. */
export function writeBridgesTab(tab: (typeof TAB)[keyof typeof TAB]): void {
  writeQuery({ [TAB_KEY]: tab === TAB.rules ? null : tab });
}
