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
  CC_MONTHS_DEFAULT,
  CC_WINDOW_DEFAULT,
  COMMAND,
  HOT_SOURCE,
} from "./consts";
import type {
  CoupledPair,
  CouplingAnswer,
  GitCouplingAnswer,
  HotSource,
  ShownCoupling,
} from "./types";

const [span, setSpan] = createSignal<number>(CC_WINDOW_DEFAULT);
const [minimum, setMinimum] = createSignal<number>(CC_MIN_DEFAULT);
const [onlyHidden, setOnlyHidden] = createSignal(false);
const [skipLarge, setSkipLarge] = createSignal(true);
const [skipUpdates, setSkipUpdates] = createSignal(true);
const [months, setMonths] = createSignal<number>(CC_MONTHS_DEFAULT);
const [source, setSource] = createSignal<HotSource>(HOT_SOURCE.git);
const [gitOn, setGitOn] = createSignal(false);
const [answer, setAnswer] = createSignal<ShownCoupling | null>(null);
const [selected, setSelected] = createSignal<string | null>(null);
const [sort, setSort] = createSignal<SortState | null>(null);

/** The number of last scans the coupling is read over. */
export const ccWindow = span;
export const setCcWindow = setSpan;
/** The months the commits are read over, when the source is the Git history. */
export const ccMonths = months;
export const setCcMonths = setMonths;
/** The source the user chose; it counts only while the project reads its Git history. */
export const ccSource = source;
export const setCcSource = setSource;
/** Whether the project reads its Git history, as the last load found out. */
export const ccGitOn = gitOn;
/** The shared scans (or commits) a pair needs at least. */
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

async function fetchGitCoupling(
  project: number,
  signal: AbortSignal,
  language: string | null,
): Promise<ShownCoupling | null> {
  try {
    const found = await runCommand<GitCouplingAnswer>(
      COMMAND.gitCoupling,
      {
        project,
        months: months(),
        min_shared: minimum(),
        only_hidden: onlyHidden(),
        language,
      },
      signal,
    );
    return found.enabled ? fromGit(found) : null;
  } catch (error) {
    if (signal.aborted) {
      throw error;
    }
    return null;
  }
}

function fromGit(found: GitCouplingAnswer): ShownCoupling {
  return {
    source: HOT_SOURCE.git,
    scans: found.commits,
    skipped: found.skipped,
    total: found.total,
    hidden: found.hidden,
    pairs: found.pairs,
  };
}

async function fetchScanCoupling(
  project: number,
  signal: AbortSignal,
  language: string | null,
): Promise<ShownCoupling> {
  const scans = await runCommand<CouplingAnswer>(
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
  return { ...scans, source: HOT_SOURCE.scan };
}

/** Loads the change coupling of a project with the filters, from the Git history if the user
 * chose it and the project reads it, else from the scans; the first pair is selected if none is.
 * The caller says whether the load is still the newest (`current`). */
export async function fetchCoupling(
  project: number,
  signal: AbortSignal,
  current: () => boolean,
  language: string | null,
): Promise<void> {
  const git =
    source() === HOT_SOURCE.git ? await fetchGitCoupling(project, signal, language) : null;
  const loaded = git ?? (await fetchScanCoupling(project, signal, language));
  if (!current()) {
    return;
  }
  setGitOn(git !== null || (source() === HOT_SOURCE.scan && gitOn()));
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
  setMonths(CC_MONTHS_DEFAULT);
  setSource(HOT_SOURCE.git);
  setGitOn(false);
  setMinimum(CC_MIN_DEFAULT);
  setOnlyHidden(false);
  setSkipLarge(true);
  setSkipUpdates(true);
  setAnswer(null);
  setSelected(null);
  setSort(null);
}
