import { createSignal } from "solid-js";
import type { StatsAddress } from "./address";
import { ApiError } from "../../shared/api/client";
import { runCommand } from "../../shared/api/commands";
import { showUsages } from "../../shared/navigation/navigation";
import { SORT_DIRECTION } from "../../shared/table/consts";
import type { SortState } from "../../shared/table/sort";
import { tooMany } from "../../shared/live/changes";
import { TOO_MANY } from "../../shared/live/consts";
import { createMarks } from "../../shared/live/marks";
import { highlightChanges } from "../../shared/live/preference";
import { rowMarks } from "./liveRows";
import { projectBusy } from "../projects/busy";
import { openHit } from "../search/search";
import {
  fetchHotspots,
  resetHotspots,
  setHotView,
  setHotWindow,
  hotView,
  hotWindow,
} from "./hotspots";
import { codeMapFolder, fetchCodeMap, resetCodeMap, setMapFolder } from "./codeMap";
import {
  ccHidden,
  ccMin,
  ccWindow,
  fetchCoupling,
  resetCoupling,
  setCcHidden,
  setCcMin,
  setCcWindow,
} from "./coupling";
import { fetchKnowledge } from "./knowledge";
import {
  COMMAND,
  FILTER_FIELD,
  KINDS_ALL,
  ORDER_CERTAIN,
  ROW_LIMIT,
  TAB,
  UNUSED_FILTERS,
} from "./consts";
import type {
  Kinds,
  Order,
  Overview,
  RankingAnswer,
  RankingName,
  Row,
  Tab,
  UnusedFilter,
} from "./types";

const [tab, setTab] = createSignal<Tab>(TAB.overview);
const [tests, setTests] = createSignal(false);
const [kinds, setKinds] = createSignal<Kinds>(KINDS_ALL);
const [language, setLanguage] = createSignal<string | null>(null);
const [order, setOrder] = createSignal<Order>(ORDER_CERTAIN);
const [hideLeftOut, setHideLeftOut] = createSignal(true);
const [assessment, setAssessment] = createSignal<UnusedFilter | null>(null);
const [overview, setOverview] = createSignal<Overview | null>(null);
const [ranking, setRanking] = createSignal<RankingAnswer | null>(null);
const [selected, setSelected] = createSignal<number | null>(null);
const [failed, setFailed] = createSignal(false);
const [tableSort, setTableSort] = createSignal<SortState | null>(null);
/** Counts the loads, so that a slow answer for a view that is no longer shown is dropped. */
let latest = 0;
/** Stops the requests of the load before when a newer one starts, so that they do not hold one of
 * the few connections of the browser while the server counts for a view nobody looks at. */
let pending: AbortController | null = null;

/** Stops the requests of the load before and returns the signal for the next load. */
function supersede(): AbortSignal {
  pending?.abort();
  pending = new AbortController();
  return pending.signal;
}

/** What the last scan did to the rows of the shown ranking; they go with the screen (ADR 0275). */
export const statsMarks = createMarks();

/** The view that is shown. */
export const statsTab = tab;
/** Whether test code counts. */
export const statsTests = tests;
/** Includes or leaves out test code; the next load asks for it. */
export const setStatsTests = setTests;
/** The kinds of symbols the ranking holds. */
export const statsKinds = kinds;
export const setStatsKinds = setKinds;
/** The language the ranking is cut to, `null` for all. */
export const statsLanguage = language;
export const setStatsLanguage = setLanguage;
/** Which count the most used symbols are sorted by. */
export const statsOrder = order;
export const setStatsOrder = setOrder;
/** The assessment or reason the unused symbols are cut to, `null` for all. */
export const statsAssessment = assessment;
export const setStatsAssessment = setAssessment;
/** Whether the symbols that the exception list leaves out stay out of the view; on by default. */
export const statsHideLeftOut = hideLeftOut;
export const setStatsHideLeftOut = setHideLeftOut;
/** The overview that was loaded last, `null` until the first answer. */
export const statsOverview = overview;
/** The ranking that was loaded last, `null` until the first answer of a tab. */
export const statsRanking = ranking;
/** Id of the selected row, `null` if none is. */
export const selectedRow = selected;
/** Selects a row. */
export const selectRow = setSelected;
/** Whether the last load failed. */
export const statsFailed = failed;

/** The sort of the table that the user chose by pressing a head, `null` for the order of the
 * answer. */
export const statsSort = tableSort;
/** Sorts the table of the ranking. */
export const sortStats = setTableSort;
/** The rows of the ranking in the order the table shows them. */
export function shownRows(): Row[] {
  return ranking()?.rows ?? [];
}

/** Shows a view, with a choice of kinds if the caller wants one (a card of types leads to a
 * ranking of types); the rows of the view before are forgotten, so no ranking shows under the wrong
 * tab while the new one loads. */
export function showTab(next: Tab, wanted?: Kinds): void {
  if (wanted !== undefined) {
    setKinds(wanted);
  }
  if (next !== tab()) {
    setRanking(null);
    setSelected(null);
    setTableSort(null);
    setTab(next);
  }
}

/** The row that is selected, if the ranking still holds it. */
export function currentRow(): Row | null {
  const answer = ranking();
  const left = answer?.left_out.map((item) => item.row) ?? [];
  return [...(answer?.rows ?? []), ...left].find((row) => row.id === selected()) ?? null;
}

/** The value of the filter of the unused symbols for one field of the request. */
function filterFor(field: keyof typeof FILTER_FIELD, name: RankingName): UnusedFilter | null {
  const chosen = assessment();
  const entry = UNUSED_FILTERS.find((candidate) => candidate.id === chosen);
  return name === TAB.unused && entry?.field === field ? entry.id : null;
}

/** The sort of the table as the request names it: the column and whether the largest comes first. */
function sortInput(sort: SortState | null) {
  return sort === null
    ? null
    : { column: sort.column, descending: sort.direction === SORT_DIRECTION.descending };
}

function rankingInput(project: number, name: RankingName) {
  return {
    project,
    ranking: name,
    // The complexity tab has no choice of kinds, so a choice made on another tab must not cut it.
    kinds: name === TAB.complexity ? KINDS_ALL : kinds(),
    language: language(),
    include_tests: tests(),
    order: order(),
    assessment: filterFor(FILTER_FIELD.assessment, name),
    reason: filterFor(FILTER_FIELD.reason, name),
    limit: ROW_LIMIT,
    // The server sorts all rows and cuts afterwards (ADR 0205).
    sort: sortInput(tableSort()),
  };
}

async function fetchOverview(project: number, mine: number, signal: AbortSignal): Promise<void> {
  const answer = await runCommand<Overview>(
    COMMAND.overview,
    { project, include_tests: tests(), language: language() },
    signal,
  );
  if (mine === latest) {
    setOverview(answer);
  }
}

/** Whether the load that runs is the one after a scan, which marks what changed (ADR 0275). */
let liveLoad = false;

/** The row of a ranking that the user has selected, by the id it has in that ranking. */
function rowSelected(answer: RankingAnswer | null): Row | null {
  return answer?.rows.find((row) => row.id === selected()) ?? null;
}

/** The id that stays selected: the same id, else the row of the same qualified name (a scan gives
 * the symbols of an edited file new ids), else the first row. */
function selectionAfter(
  rows: readonly Row[],
  id: number | null,
  held: Row | null,
  first: number | null,
) {
  const named =
    held === null ? undefined : rows.find((row) => row.qualified_name === held.qualified_name);
  return rows.some((row) => row.id === id) ? id : (named?.id ?? first);
}

/** The marks of the rows that a scan added or changed; none when there are too many. */
function showRankingChanges(before: RankingAnswer | null, after: RankingAnswer): void {
  if (before === null || !highlightChanges()) {
    return;
  }
  const marks = rowMarks(before.rows, after.rows);
  if (marks.size === 0) {
    return; // A second signal of the same scan finds nothing new: the marks stay.
  }
  statsMarks.replace(tooMany(marks, after.rows.length, TOO_MANY) ? new Map() : marks);
}

async function fetchRanking(
  project: number,
  view: RankingName,
  [mine, signal]: [number, AbortSignal],
): Promise<void> {
  const answer = await runCommand<RankingAnswer>(
    COMMAND.ranking,
    rankingInput(project, view),
    signal,
  );
  if (mine === latest) {
    const first = answer.rows[0]?.id ?? null;
    const before = ranking();
    const held = rowSelected(before);
    setRanking(answer);
    setSelected((id) => selectionAfter(answer.rows, id, held, first));
    if (liveLoad) {
      showRankingChanges(before, answer);
    }
  }
}

/** The load of the view itself: the overview has none, the hotspots and the code map their own
 * commands, the other tabs a ranking. */
function fetchOwn(project: number, view: Tab, load: [number, AbortSignal]): Promise<void> {
  const [mine, signal] = load;
  if (view === TAB.hotspots) {
    return fetchHotspots(project, signal, () => mine === latest, language());
  }
  if (view === TAB.changeCoupling) {
    return fetchCoupling(project, signal, () => mine === latest, language());
  }
  if (view === TAB.knowledge) {
    return fetchKnowledge(project, signal, () => mine === latest);
  }
  if (view === TAB.codeMap) {
    return fetchCodeMap(project, signal, () => mine === latest);
  }
  return view === TAB.overview ? Promise.resolve() : fetchRanking(project, view, load);
}

/** The overview feeds the cards, the counter of the tab and the histogram, so every view loads it
 * next to its own ranking. */
async function fetchView(project: number, view: Tab, load: [number, AbortSignal]): Promise<void> {
  const [mine, signal] = load;
  const own = fetchOwn(project, view, load);
  await Promise.all([fetchOverview(project, mine, signal), own]);
}

/** Loads the view that is shown for a project. A failure is kept for the screen. Only the answers
 * of the newest load are kept, so a slow answer for an older filter, tab or project is dropped. */
export async function loadStats(project: number, live = false): Promise<void> {
  // The numbers are counted and stored when they are first asked for, which collides with the
  // write of a scan (`STO-302`); the screen loads again when the scan has ended.
  if (projectBusy(project)) {
    return;
  }
  const mine = ++latest;
  const signal = supersede();
  liveLoad = live;
  if (!live) {
    statsMarks.clear();
  }
  try {
    await fetchView(project, tab(), [mine, signal]);
    if (mine === latest) {
      setFailed(false);
    }
  } catch (error) {
    if (mine === latest) {
      setFailed(error instanceof ApiError || error instanceof TypeError);
    }
  }
}

/** Shows a symbol of a ranking in the explorer: the type, or the type that holds the member. */
export function openRow(project: number, row: Row): void {
  openHit({
    id: row.id,
    name: row.name,
    qualified_name: row.qualified_name,
    kind: row.kind,
    path: row.path,
    parent: row.parent,
    project,
    project_name: "",
  });
}

/** Shows the usages of a symbol of a ranking. */
export function openRowUsages(row: Row): void {
  showUsages(row.id);
}

/** Moves the selection by `step` rows, staying inside the ranking. */
export function moveSelection(step: number): void {
  const rows = shownRows();
  const at = rows.findIndex((row) => row.id === selected());
  const next = rows[Math.min(Math.max(at + step, 0), rows.length - 1)];
  if (next !== undefined) {
    setSelected(next.id);
  }
}

/** Puts the question of an address into the signals, when the screen opens (ADR 0157). */
export function applyStatsAddress(from: StatsAddress): void {
  setTab(from.tab);
  setTests(from.tests);
  setKinds(from.kinds);
  setLanguage(from.language);
  setOrder(from.order);
  setAssessment(from.assessment);
  setHideLeftOut(from.hideLeftOut);
  setTableSort(from.sort);
  setHotWindow(from.hotWindow);
  setHotView(from.hotView);
  setCcWindow(from.ccWindow);
  setCcMin(from.ccMin);
  setCcHidden(from.ccHidden);
  setMapFolder(from.folder);
}

/** The question the signals hold now, for the address. */
export function statsAddress(): StatsAddress {
  return {
    tab: tab(),
    tests: tests(),
    kinds: kinds(),
    language: language(),
    order: order(),
    assessment: assessment(),
    hideLeftOut: hideLeftOut(),
    sort: tableSort(),
    hotWindow: hotWindow(),
    hotView: hotView(),
    ccWindow: ccWindow(),
    ccMin: ccMin(),
    ccHidden: ccHidden(),
    folder: codeMapFolder(),
  };
}

/** The project whose statistics the signals hold. */
let shown: number | null = null;

/** Tells which project the screen shows. Tab, filters, rows and selection of another project are
 * forgotten: its language may not exist here and its rows must not show under this name. */
export function enterProject(project: number): void {
  if (shown !== null && shown !== project) {
    resetStats();
  }
  shown = project;
}

/** Forgets everything; for tests and when the project changes. */
export function resetStats(): void {
  latest += 1;
  pending?.abort();
  pending = null;
  shown = null;
  setTab(TAB.overview);
  setTests(false);
  setKinds(KINDS_ALL);
  setLanguage(null);
  setOrder(ORDER_CERTAIN);
  setAssessment(null);
  setHideLeftOut(true);
  setTableSort(null);
  resetHotspots();
  resetCoupling();
  resetCodeMap();
  setOverview(null);
  setRanking(null);
  setSelected(null);
  setFailed(false);
}
