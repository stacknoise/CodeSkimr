import { createSignal } from "solid-js";
import type { SortState } from "../../shared/table/sort";
import { DEFAULT_SORT } from "./consts";

const [findingSort, setFindingSort] = createSignal<SortState | null>(DEFAULT_SORT);
const [ruleSort, setRuleSort] = createSignal<SortState | null>(null);

/** How the table of the findings is sorted; `null` keeps the order of the answer. */
export const sortOfFindings = findingSort;
/** Sorts the table of the findings. */
export const sortFindingsBy = setFindingSort;
/** How the table of the rules is sorted; `null` keeps the order of the file. */
export const sortOfRules = ruleSort;
/** Sorts the table of the rules. */
export const sortRulesBy = setRuleSort;
