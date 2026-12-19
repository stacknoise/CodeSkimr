import { createSignal } from "solid-js";
import { navigate } from "../../app/router";
import { EXPLORER_ROUTE } from "../../app/consts";
import { runCommand } from "../../shared/api/commands";
import { requestFocus } from "../../shared/navigation/navigation";
import type { SortState } from "../../shared/table/sort";
import { COMMAND, HOT_VIEW, HOT_WINDOW_DEFAULT } from "./consts";
import type { HotFile, HotspotsAnswer, HotView, SeriesAnswer } from "./types";

const [span, setSpan] = createSignal<number>(HOT_WINDOW_DEFAULT);
const [view, setView] = createSignal<HotView>(HOT_VIEW.map);
const [answer, setAnswer] = createSignal<HotspotsAnswer | null>(null);
const [series, setSeries] = createSignal<SeriesAnswer | null>(null);
const [selected, setSelected] = createSignal<string | null>(null);
const [sort, setSort] = createSignal<SortState | null>(null);

/** The number of last scans the changes are counted over. */
export const hotWindow = span;
export const setHotWindow = setSpan;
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
    if (selected() === path) {
      setSeries(loaded);
    }
  } catch {
    setSeries(null);
  }
}

/** Selects a file and loads its series. */
export function selectHot(project: number, path: string): void {
  setSelected(path);
  void loadSeries(project, path);
}

/** Loads the hotspots of a project over the window; the first file is selected if none is. The
 * caller says whether the load is still the newest (`current`). */
export async function fetchHotspots(
  project: number,
  signal: AbortSignal,
  current: () => boolean,
  language: string | null,
): Promise<void> {
  const loaded = await runCommand<HotspotsAnswer>(
    COMMAND.hotspots,
    { project, window: span(), language },
    signal,
  );
  if (!current()) {
    return;
  }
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
  setView(HOT_VIEW.map);
  setAnswer(null);
  setSeries(null);
  setSelected(null);
  setSort(null);
}
