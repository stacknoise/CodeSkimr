import { createSignal } from "solid-js";
import { navigate } from "../../app/router";
import { EXPLORER_ROUTE } from "../../app/consts";
import { runCommand } from "../../shared/api/commands";
import { requestFocus } from "../../shared/navigation/navigation";
import type { SortState } from "../../shared/table/sort";
import {
  CC_KEY_SEPARATOR,
  CC_MAX_FILES,
  CC_MIN_DEFAULT,
  CC_WINDOW_DEFAULT,
  COMMAND,
} from "./consts";
import type { CoupledPair, CouplingAnswer } from "./types";

const [span, setSpan] = createSignal<number>(CC_WINDOW_DEFAULT);
const [minimum, setMinimum] = createSignal<number>(CC_MIN_DEFAULT);
const [onlyHidden, setOnlyHidden] = createSignal(false);
const [skipLarge, setSkipLarge] = createSignal(true);
const [skipUpdates, setSkipUpdates] = createSignal(true);
const [answer, setAnswer] = createSignal<CouplingAnswer | null>(null);
const [selected, setSelected] = createSignal<string | null>(null);
const [sort, setSort] = createSignal<SortState | null>(null);

/** The number of last scans the coupling is read over. */
export const ccWindow = span;
export const setCcWindow = setSpan;
/** The shared scans a pair needs at least. */
export const ccMin = minimum;
export const setCcMin = setMinimum;
/** Whether only the pairs without a dependency in the code are shown. */
export const ccHidden = onlyHidden;
export const setCcHidden = setOnlyHidden;
/** Whether scans with many changed files are left out. */
export const ccSkipLarge = skipLarge;
export const setCcSkipLarge = setSkipLarge;
/** Whether scans after a program update are left out. */
export const ccSkipUpdates = skipUpdates;
export const setCcSkipUpdates = setSkipUpdates;
/** The change coupling that was loaded last, `null` until the first answer. */
export const coupling = answer;
/** The sort the user chose in the table, `null` for the order of the answer. */
export const ccSort = sort;
export const sortCc = setSort;

/** The key of a pair: the two paths. */
export function pairKey(pair: CoupledPair): string {
  return `${pair.a}${CC_KEY_SEPARATOR}${pair.b}`;
}

/** The key of the selected pair. */
export const ccSelected = selected;
export const selectCc = setSelected;

/** The pair that is selected, if the answer still holds it. */
export function currentPair(): CoupledPair | null {
  return answer()?.pairs.find((pair) => pairKey(pair) === selected()) ?? null;
}

/** Loads the change coupling of a project with the filters; the first pair is selected if none
 * is. The caller says whether the load is still the newest (`current`). */
export async function fetchCoupling(
  project: number,
  signal: AbortSignal,
  current: () => boolean,
  language: string | null,
): Promise<void> {
  const loaded = await runCommand<CouplingAnswer>(
    COMMAND.changeCoupling,
    {
      project,
      window: span(),
      min_shared: minimum(),
      only_hidden: onlyHidden(),
      max_files: skipLarge() ? CC_MAX_FILES : 0,
      skip_updates: skipUpdates(),
      language,
    },
    signal,
  );
  if (!current()) {
    return;
  }
  setAnswer(loaded);
  const keep = loaded.pairs.some((pair) => pairKey(pair) === selected());
  const first = loaded.pairs[0];
  setSelected(keep ? selected() : first === undefined ? null : pairKey(first));
}

/** Shows one file of a pair in the explorer: its first type. */
export function openFile(type: number | null): void {
  if (type === null) {
    return;
  }
  requestFocus({ type, member: null, kind: null });
  navigate(EXPLORER_ROUTE.path);
}

/** Forgets the change coupling; for tests and when the project changes. */
export function resetCoupling(): void {
  setSpan(CC_WINDOW_DEFAULT);
  setMinimum(CC_MIN_DEFAULT);
  setOnlyHidden(false);
  setSkipLarge(true);
  setSkipUpdates(true);
  setAnswer(null);
  setSelected(null);
  setSort(null);
}
