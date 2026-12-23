import { readQuery, writeQuery } from "../../shared/navigation/screenState";
import { sortOf, sortText, type SortState } from "../../shared/table/sort";
import { ADDRESS, RULE_ALL, SEVERITY_ALL, TAB, type Tab } from "./consts";
import type { FindingFilter } from "./order";

/** What the address of the screen holds: the question the user asked (ADR 0157). */
export interface ConventionsAddress {
  tab: Tab;
  filter: FindingFilter;
  sort: SortState | null;
  rulesSort: SortState | null;
}

/** The address as the screen starts with it: a part that is missing or not known is the default. */
export function readConventionsAddress(query: URLSearchParams = readQuery()): ConventionsAddress {
  return {
    tab: query.get(ADDRESS.tab) === TAB.rules ? TAB.rules : TAB.check,
    filter: {
      text: query.get(ADDRESS.text) ?? "",
      rule: query.get(ADDRESS.rule) ?? RULE_ALL,
      severity: query.get(ADDRESS.severity) ?? SEVERITY_ALL,
      language: query.get(ADDRESS.language),
    },
    sort: sortOf(query.get(ADDRESS.sort)),
    rulesSort: sortOf(query.get(ADDRESS.rulesSort)),
  };
}

/** Writes the question into the address; what has its default is left out. */
export function writeConventionsAddress(now: ConventionsAddress): void {
  writeQuery({
    [ADDRESS.tab]: now.tab === TAB.check ? null : now.tab,
    [ADDRESS.text]: now.filter.text,
    [ADDRESS.rule]: now.filter.rule,
    [ADDRESS.severity]: now.filter.severity,
    [ADDRESS.language]: now.filter.language,
    [ADDRESS.sort]: sortText(now.sort),
    [ADDRESS.rulesSort]: sortText(now.rulesSort),
  });
}
