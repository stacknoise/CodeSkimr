import { createSignal } from "solid-js";
import { navigate } from "../../app/router";
import { EXPLORER_ROUTE } from "../../app/consts";
import { runCommand } from "../../shared/api/commands";
import { requestFocus } from "../../shared/navigation/navigation";
import type { SortState } from "../../shared/table/sort";
import { COMMAND, HOT_MONTHS_DEFAULT, HOT_SOURCE, HOT_VIEW, HOT_WINDOW_DEFAULT } from "./consts";
import type {
  GitHotspotsAnswer,
  HotFile,
  HotSource,
  HotspotsAnswer,
  HotView,
  SeriesAnswer,
  ShownHotspots,
} from "./types";

const [span, setSpan] = createSignal<number>(HOT_WINDOW_DEFAULT);
const [view, setView] = createSignal<HotView>(HOT_VIEW.map);
const [months, setMonths] = createSignal<number>(HOT_MONTHS_DEFAULT);
const [source, setSource] = createSignal<HotSource>(HOT_SOURCE.git);
const [gitOn, setGitOn] = createSignal(false);
const [answer, setAnswer] = createSignal<ShownHotspots | null>(null);
const [series, setSeries] = createSignal<SeriesAnswer | null>(null);
const [selected, setSelected] = createSignal<string | null>(null);
const [sort, setSort] = createSignal<SortState | null>(null);

/** The number of last scans the changes are counted over. */
export const hotWindow = span;
export const setHotWindow = setSpan;
/** The months the commits are counted over, when the source is the Git history. */
export const hotMonths = months;
export const setHotMonths = setMonths;
/** The source the user chose; it counts only while the project reads its Git history. */
export const hotSource = source;
export const setHotSource = setSource;
/** Whether the project reads its Git history, as the last load found out. */
export const hotGitOn = gitOn;
/** Whether the files are shown as a picture or as a table. */
export const hotView = view;
export const setHotView = setView;
/** The hotspots that were loaded last, `null` until the first answer. */
export const hotspots = answer;
/** The series of the selected file, `null` until it is loaded. */
export const hotSeries = series;
/** The path of the selected file. */
export const hotSelected = selected;
/** The sort the user chose in the table, `null` for the order of the answer. */
export const hotSort = sort;
export const sortHot = setSort;

/** The file that is selected, if the answer still holds it. */
export function currentHot(): HotFile | null {
  return answer()?.files.find((file) => file.path === selected()) ?? null;
}

/** Loads the series of the selected file; a failure leaves the panel without a chart. */
export async function loadSeries(project: number, path: string): Promise<void> {
  setSeries(null);
  try {
    const loaded = await runCommand<SeriesAnswer>(COMMAND.hotspotSeries, {
      project,
      path,
      window: span(),
    });
    if (selected() === path && answer()?.source === HOT_SOURCE.scan) {
      setSeries(loaded);
    }
  } catch {
    setSeries(null);
  }
}

/** Selects a file and loads its series. */
export function selectHot(project: number, path: string): void {
  setSelected(path);
  if (answer()?.source === HOT_SOURCE.scan) {
    void loadSeries(project, path);
  } else {
    setSeries(null);
  }
}

/** The hotspots of the Git history in the shape of the ones of the scans, or `null` while the
 * project does not read its Git history or the command cannot answer. A load that was given up
 * (`signal`) still ends the whole load. */
async function fetchGitHotspots(
  project: number,
  signal: AbortSignal,
  language: string | null,
): Promise<ShownHotspots | null> {
  try {
    const found = await runCommand<GitHotspotsAnswer>(
      COMMAND.gitHotspots,
      { project, months: months(), language },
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

function fromGit(found: GitHotspotsAnswer): ShownHotspots {
  return {
    source: HOT_SOURCE.git,
    scans: found.months,
    enough: true,
    min_scans: 0,
    change_limit: found.commit_limit,
    complexity_limit: found.complexity_limit,
    files: found.files.map((file) => ({
      path: file.path,
      changes: file.commits,
      complexity: file.complexity,
      complexity_before: null,
      trend: null,
      loc: file.loc,
      first_type: file.first_type,
      hot: file.hot,
      rank: file.rank,
    })),
    total: found.total,
    hot: found.hot,
  };
}

/** Loads the hotspots of a project: the commits of the Git history while the project reads them
 * and the user did not choose the scans, otherwise the changes between scans over the window. The
 * first file is selected if none is. The caller says whether the load is still the newest
 * (`current`). */
export async function fetchHotspots(
  project: number,
  signal: AbortSignal,
  current: () => boolean,
  language: string | null,
): Promise<void> {
  const git =
    source() === HOT_SOURCE.git ? await fetchGitHotspots(project, signal, language) : null;
  const loaded: ShownHotspots = git ?? {
    ...(await runCommand<HotspotsAnswer>(
      COMMAND.hotspots,
      { project, window: span(), language },
      signal,
    )),
    source: HOT_SOURCE.scan,
  };
  if (!current()) {
    return;
  }
  setGitOn(git !== null || (source() === HOT_SOURCE.scan && gitOn()));
  setAnswer(loaded);
  const keep = loaded.files.some((file) => file.path === selected());
  const first = loaded.files[0]?.path ?? null;
  const next = keep ? selected() : first;
  if (next !== null) {
    selectHot(project, next);
  } else {
    setSelected(null);
    setSeries(null);
  }
}

/** Shows a file in the explorer: its first type. */
export function openHot(file: HotFile): void {
  if (file.first_type === null) {
    return;
  }
  requestFocus({ type: file.first_type, member: null, kind: null });
  navigate(EXPLORER_ROUTE.path);
}

/** Forgets the hotspots; for tests and when the project changes. */
export function resetHotspots(): void {
  setSpan(HOT_WINDOW_DEFAULT);
  setMonths(HOT_MONTHS_DEFAULT);
  setSource(HOT_SOURCE.git);
  setGitOn(false);
  setView(HOT_VIEW.map);
  setAnswer(null);
  setSeries(null);
  setSelected(null);
  setSort(null);
}
