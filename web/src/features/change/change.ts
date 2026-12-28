import { createSignal } from "solid-js";
import { CERTAINTY, type Certainty } from "../../shared/certainty/consts";
import { runCommand } from "../../shared/api/commands";
import { activeProject, openProject } from "../../shared/project/active";
import { navigate } from "../../app/router";
import { CHANGE_ROUTE } from "../../app/consts";
import { failed, type Failure } from "../explorer/failure";
import { COMMAND_RELEASES_LIST } from "../scan/consts";
import type {
  ReleaseEntry,
  ReleaseListAnswer,
  SnapshotEntry,
  SnapshotListAnswer,
} from "../scan/types";
import type { ChangeAddress } from "./address";
import { changeFilter, filterInput, kindsOf, patchFilter, resetFilter } from "./filter";
import { SORT_DIRECTION } from "../../shared/table/consts";
import { compareOrder, impactOrder, METRICS_ORDER, sortCompareBy, sortImpactBy } from "./order";
import {
  COMMAND,
  NAMING_RULES_DIFFER,
  COMPARE_COLUMN,
  METRIC_ALL,
  METRICS_LEVEL,
  METRICS_SORT_FIELD,
  MIN_SCANS,
  TAB,
} from "./consts";
import { factsOf, firstToSelect, impactRows } from "./rows";
import { metricAvailable } from "./metrics";
import type { ChangeAnswer, MetricsAnswer, Selection } from "./types";

type Tab = (typeof TAB)[keyof typeof TAB];

const NO_SELECTION: Selection = { base: null, target: null };
/** A scan id that no scan has, for the lookup of a choice that is not made. */
const NO_SCAN = -1;

const [tab, setTab] = createSignal<Tab>(TAB.impact);
const [metrics, setMetrics] = createSignal<MetricsAnswer | null>(null);
const [metricsFailure, setMetricsFailure] = createSignal<Failure | null>(null);
const [metricsReading, setMetricsReading] = createSignal(false);
const [metricsLevel, setMetricsLevel] = createSignal<string>(METRICS_LEVEL.member);
const [metricsMetric, setMetricsMetric] = createSignal<string>(METRIC_ALL);
/** Counts the reads of the metrics, so that an answer for a pair that is no longer shown is dropped. */
let latestMetrics = 0;
const [scans, setScans] = createSignal<SnapshotListAnswer | null>(null);
const [releases, setReleases] = createSignal<readonly ReleaseEntry[]>([]);
const [answer, setAnswer] = createSignal<ChangeAnswer | null>(null);
const [failure, setFailure] = createSignal<Failure | null>(null);
/** Whether the default pair cannot be compared (naming rules differ): no error, a calm hint. */
const [noBase, setNoBase] = createSignal(false);
const [reading, setReading] = createSignal(false);
const [picked, setPicked] = createSignal<Selection>(NO_SELECTION);
/** The pair the registry chose when nothing was picked: while the user keeps it, a scan that ends
 * moves it on to the newest pair (ADR 0275). */
let defaultPair: Selection | null = null;
const [rowKey, setRowKey] = createSignal<string | null>(null);
const [onlyOpen, setOnlyOpen] = createSignal(true);
const [kinds, setKinds] = createSignal<string[]>([]);
/** The filter the answer that is shown was read with, as text; tells whether a change of the filter
 * needs another read. */
let loadedFilter = "";
/** Counts the loads, so that an answer for a project or a pair that is no longer shown is dropped. */
let latest = 0;
/** The scan a button of the history asked to compare with the current one; the screen takes it
 * when it opens. */
let requestedBase: number | null = null;
/** The scan the history asked to compare against; `null` is the current one. */
let requestedTarget: number | null = null;
/** The further scans of a target that is made of several (ADR 0278). */
let requestedMore: readonly number[] = [];

/** The view that is shown. */
export const changeTab = tab;
/** The metric changes of the pair that is compared; `null` until they are read. */
export const changeMetrics = metrics;
/** The failure of the last read of the metrics; `null` if it worked. */
export const changeMetricsFailure = metricsFailure;
/** Whether the metrics are being read. */
export const changeMetricsReading = metricsReading;
/** The level the metrics are read for: `member`, `type` or `module`. */
export const changeMetricsLevel = metricsLevel;
/** The metric the lists are narrowed to, or the value that shows all. */
export const changeMetricsMetric = metricsMetric;
/** Narrows the lists of the metrics to one metric. */
export const showMetricsMetric = setMetricsMetric;

/** The sort the server applies to each of the two lists of the metrics before it cuts them
 * (ADR 0205): that of the table of the list. */
function metricsSortInput(): Record<string, { column: string; descending: boolean }> {
  const input: Record<string, { column: string; descending: boolean }> = {};
  const sides = [
    { field: METRICS_SORT_FIELD.worse, state: METRICS_ORDER.worse[0]() },
    { field: METRICS_SORT_FIELD.better, state: METRICS_ORDER.better[0]() },
  ];
  for (const { field, state } of sides) {
    if (state !== null) {
      input[field] = {
        column: state.column,
        descending: state.direction === SORT_DIRECTION.descending,
      };
    }
  }
  return input;
}

/** The sort the metrics that are shown were read with, as text. */
let loadedMetricsSort = "";

/** Reads the metrics again if the sort of one of the two lists holds back other objects than the
 * answer that is shown was read with. */
export function reloadMetricsForSort(project: number): void {
  if (metrics() !== null && JSON.stringify(metricsSortInput()) !== loadedMetricsSort) {
    void loadMetrics(project);
  }
}

/** The further target snapshots of a combined target as the `more_targets` input (ADR 0278). */
function moreTargetsOf(): { more_targets?: number[] } {
  const list = scans();
  const more = (picked().more ?? []).flatMap((scan) =>
    list === null ? [] : (snapshotOf(list, scan) ?? []),
  );
  return more.length === 0 ? {} : { more_targets: more };
}

/** Reads the metric changes between the two scans of the answer that is shown (`scans.metrics`),
 * for the level that is chosen. The pair is the one the comparison resolved, so both views show the
 * same two scans. */
export async function loadMetrics(project: number): Promise<void> {
  const compared = answer();
  if (compared === null) {
    return;
  }
  const mine = ++latestMetrics;
  setMetricsReading(true);
  setMetricsFailure(null);
  const sort = metricsSortInput();
  try {
    const read = await runCommand<MetricsAnswer>(COMMAND.metrics, {
      project,
      base: compared.base.snapshot,
      target: compared.target.snapshot,
      ...moreTargetsOf(),
      level: metricsLevel(),
      ...sort,
    });
    if (mine === latestMetrics) {
      loadedMetricsSort = JSON.stringify(sort);
      setMetrics(read);
    }
  } catch (error) {
    if (mine === latestMetrics) {
      setMetrics(null);
      setMetricsFailure(failed(error));
    }
  } finally {
    if (mine === latestMetrics) {
      setMetricsReading(false);
    }
  }
}

/** Chooses the level of the metrics and reads them again. */
export function chooseMetricsLevel(project: number, level: string): void {
  setMetricsLevel(level);
  if (!metricAvailable(metricsMetric(), level)) {
    setMetricsMetric(METRIC_ALL);
  }
  void loadMetrics(project);
}

/** Forgets the metrics that were read, because the pair of scans changed or the screen was left. */
function forgetMetrics(): void {
  latestMetrics += 1;
  setMetrics(null);
  setMetricsFailure(null);
  setMetricsReading(false);
}

/** Shows a view; the metrics are read when their view opens and they are not there yet. */
export function showChangeTab(next: Tab): void {
  setTab(next);
  const project = activeProject();
  if (next === TAB.metrics && project !== null && metrics() === null && !metricsReading()) {
    void loadMetrics(project);
  }
}
/** The kept snapshots of the project, newest first; `null` until they are read. */
export const changeScans = scans;

/** The id of the newest snapshot (a view written for another one is stale, ADR 0157), `null` while the list is not read or empty. */
export function newestSnapshot(): number | null {
  return scans()?.snapshots[0]?.snapshot ?? null;
}
/** The releases of the project, newest first (ADR 0290); empty until read and for a project
 * without one. */
export const changeReleases = releases;
/** The comparison that was read; `null` while there is none. */
export const changeAnswer = answer;
/** The failure of the last read; `null` if it worked. */
export const changeFailure = failure;
/** Whether the pair the registry chose cannot be compared, so the screen asks for a base. */
export const changeNoBase = noBase;
/** Whether a comparison is being read. */
export const changeReading = reading;
/** The two scans the selectors show: those of the answer, or what the user picked. */
export const changePicked = picked;
/** Picks the two scans of the next comparison; a failure belongs to the pair it was read for and
 * goes with it. */
export function pickScans(pair: Selection): void {
  setFailure(null);
  setNoBase(false);
  setPicked(pair);
}
/** The scans the user picked. A screen that asks for a base (`noBase`) shows the newest scan as the
 * target, but nothing was picked: the registry decides again, or the same answer (`CMP-301`) would
 * show as an error instead of the calm hint. */
function chosen(): Selection {
  return noBase() ? NO_SELECTION : picked();
}
/** The key of the row of the table that is selected. */
export const changeRowKey = rowKey;
/** Selects a row of the table. */
export const selectChangeRow = setRowKey;
/** The kinds of symbol that any answer of this comparison had, for the choice in the filter: the
 * server narrows the lists to the kind that is chosen, so the choice must not shrink with them. */
export const changeKinds = kinds;

/** Whether the list of usages shows only the places that were not touched. */
export const changeOnlyOpen = onlyOpen;
/** Switches the list of usages between the open places and all. */
export const showOnlyOpen = setOnlyOpen;

/** Which usages of the selected symbol the list shows by their certainty (ADR 0171). */
const [certainty, setCertainty] = createSignal<Certainty>(CERTAINTY.all);
export const changeCertainty = certainty;
export const setChangeCertainty = setCertainty;

/** Keeps the row that is selected if the new answer has it, and takes the first one otherwise. */
function keepRow(read: ChangeAnswer | null): void {
  const rows = read === null ? [] : impactRows(read);
  const current = rowKey();
  setRowKey(rows.some((row) => row.key === current) ? current : (firstToSelect(rows)?.key ?? null));
}

/** The snapshot that the scan with the id `scan` wrote or confirmed, `null` if the list does not
 * have it. */
function entryOf(list: SnapshotListAnswer, scan: number | null): SnapshotEntry | null {
  return (
    list.snapshots.find((entry) => entry.scan === scan || entry.scans.includes(scan ?? NO_SCAN)) ??
    null
  );
}

/** The id of the snapshot of the scan, `null` if the list does not have it. */
function snapshotOf(list: SnapshotListAnswer, scan: number | null): number | null {
  return entryOf(list, scan)?.snapshot ?? null;
}

/** The releases of the project. A failed read leaves none: the selectors then show the snapshots
 * alone, as for a project without a release. */
async function readReleases(project: number): Promise<readonly ReleaseEntry[]> {
  try {
    return (await runCommand<ReleaseListAnswer>(COMMAND_RELEASES_LIST, { project })).releases;
  } catch {
    return [];
  }
}

/** The sort the server applies before it cuts the lists (ADR 0205): that of the table of the view
 * that is shown. The view of the metrics has its own lists and its own request. */
function sortInput(): { sort?: { column: string; descending: boolean } } {
  const state =
    tab() === TAB.impact ? impactOrder() : tab() === TAB.compare ? compareOrder() : null;
  // The column "from" is sorted in the browser only: the server does not know it.
  return state === null || state.column === COMPARE_COLUMN.from
    ? {}
    : {
        sort: { column: state.column, descending: state.direction === SORT_DIRECTION.descending },
      };
}

/** What the request holds back or orders: the filter and the sort. */
function requestFilter() {
  return { ...filterInput(changeFilter()), ...sortInput() };
}

/** The input of the comparison: only the scans that were picked, so the registry decides the rest.
 * The scans are named by their snapshot, which scans without a change share. */
function inputOf(project: number, list: SnapshotListAnswer, wanted: Selection) {
  const base = snapshotOf(list, wanted.base);
  const target = snapshotOf(list, wanted.target);
  const more = (wanted.more ?? []).flatMap((scan) => snapshotOf(list, scan) ?? []);
  const filter: Record<string, unknown> = requestFilter();
  if (more.length === 0) {
    delete filter.only_in_between;
    delete filter.only_from;
  }
  return {
    project,
    ...filter,
    ...(base === null ? {} : { base }),
    ...(target === null ? {} : { target }),
    ...(more.length === 0 ? {} : { more_targets: more }),
  };
}

/** Adds the kinds of the rows of `read` to the kinds the filter offers. */
function rememberKinds(read: ChangeAnswer | null): void {
  if (read === null) {
    return;
  }
  setKinds((known) => kindsOf([...known.map(kindFacts), ...impactRows(read).map(factsOf)]));
}

/** What `kindsOf` needs of a kind that is already known. */
function kindFacts(kind: string) {
  return { cause: "", kind, name: "", visibility: null, open: 0 };
}

/** The snapshots the selectors show after a read: those the user picked, if the list still has
 * them, and the ones the registry chose for the rest. Each is named by the scan that wrote it. */
function shown(list: SnapshotListAnswer, wanted: Selection, read: ChangeAnswer): Selection {
  const named = (scan: number | null, fallback: number) =>
    (entryOf(list, scan) ?? entryOf(list, fallback))?.scan ?? fallback;
  const more = (wanted.more ?? []).filter((scan) => entryOf(list, scan) !== null);
  return {
    base: named(wanted.base, read.base.scan),
    target: named(wanted.target, read.target.scan),
    ...(more.length === 0 ? {} : { more }),
  };
}

/** Shows a comparison that was read: the answer, the pair the selectors name and the row. */
function showRead(
  project: number,
  list: SnapshotListAnswer,
  wanted: Selection,
  read: ChangeAnswer | null,
): void {
  forgetMetrics();
  setAnswer(read);
  rememberKinds(read);
  const pair = read === null ? NO_SELECTION : shown(list, wanted, read);
  defaultPair = wanted.base === null && wanted.target === null ? pair : defaultPair;
  setPicked(pair);
  if (
    (pair.more ?? []).length === 0 &&
    (changeFilter().inBetween || changeFilter().from !== null)
  ) {
    patchFilter({ inBetween: false, from: null });
  }
  keepRow(read);
  if (tab() === TAB.metrics) {
    void loadMetrics(project);
  }
}

/** Shows what went wrong. A default pair that cannot be compared is no error of the user: the
 * newest snapshot stays the target and the screen asks for a base. */
function showFailure(read: Failure, wanted: Selection): void {
  const isDefault =
    wanted.base === null && wanted.target === null && (wanted.more ?? []).length === 0;
  const newest = scans()?.snapshots[0]?.scan ?? null;
  if (isDefault && read.code === NAMING_RULES_DIFFER && newest !== null) {
    setPicked({ base: null, target: newest });
    setNoBase(true);
    return;
  }
  setFailure(read);
}

/** Reads the snapshots of the project and, if there are two, their comparison with the usages the
 * difference hits (`scans.impact` also holds everything `scans.compare` has, so one call serves
 * both views). Without `wanted` the registry compares the newest scan with the one before it. */
export async function loadChange(
  project: number,
  wanted: Selection = chosen(),
  quiet = false,
): Promise<void> {
  const mine = ++latest;
  loadedFilter = JSON.stringify(requestFilter());
  // A reading that a scan caused shows no wait: the screen keeps what it shows until the new
  // answer is there (ADR 0275).
  setReading(!quiet);
  setFailure(null);
  setNoBase(false);
  try {
    const list = await runCommand<SnapshotListAnswer>(COMMAND.list, { project });
    if (mine !== latest) {
      return;
    }
    const named = await readReleases(project);
    if (mine !== latest) {
      return;
    }
    setReleases(named);
    setScans(list);
    const read =
      list.snapshots.length < MIN_SCANS
        ? null
        : await runCommand<ChangeAnswer>(COMMAND.impact, inputOf(project, list, wanted));
    if (mine === latest) {
      showRead(project, list, wanted, read);
    }
  } catch (error) {
    if (mine === latest) {
      setAnswer(null);
      showFailure(failed(error), wanted);
    }
  } finally {
    if (mine === latest) {
      setReading(false);
    }
  }
}

/** Reads the comparison again because a scan ended while the screen is open, without a wait on the
 * screen. A user who kept the pair the registry chose is moved on to the newest pair; one who picked
 * scans keeps them. The selected row and the scrolls stay (ADR 0275). */
export function refreshChange(project: number): Promise<void> {
  const now = chosen();
  const keeps =
    defaultPair === null || now.base !== defaultPair.base || now.target !== defaultPair.target;
  return loadChange(project, keeps ? now : NO_SELECTION, true);
}

/** Reads the comparison again if the filter or the sort holds back other symbols than the answer
 * that is shown was read with. The server applies the filter before it cuts the lists, so a search also finds the
 * symbols that a cut list leaves out (#826). */
export function reloadForFilter(project: number): void {
  if (JSON.stringify(requestFilter()) !== loadedFilter) {
    void loadChange(project);
  }
}

/** Asks the screen "Change" to compare a scan of the list (`base` is its `scan` id) with the
 * current one: the view "Comparison" opens with that scan as the base. */
export function compareWithCurrent(project: number, base: number): void {
  compareScans(project, base, null);
}

/** Asks the screen "Change" to compare two scans (their `scan` ids; a snapshot is named by the
 * scan that wrote it): the view "Comparison" opens with them as base and target. `target` `null`
 * is the current snapshot. */
export function compareScans(
  project: number,
  base: number,
  target: number | null,
  more: readonly number[] = [],
): void {
  requestedBase = base;
  requestedTarget = target;
  requestedMore = more;
  setTab(TAB.compare);
  openProject(project);
  navigate(CHANGE_ROUTE.path);
}

/** Forgets what was read and takes the request of the history, if there is one; called when the
 * screen opens or the project changes. Returns the choice the first read starts with. */
export function enterChange(restored: ChangeAddress | null = null): Selection {
  latest += 1;
  setScans(null);
  setReleases([]);
  setAnswer(null);
  setFailure(null);
  setNoBase(false);
  setReading(false);
  setRowKey(null);
  setKinds([]);
  forgetMetrics();
  setMetricsMetric(METRIC_ALL);
  resetFilter();
  const asked = requestedBase !== null || requestedTarget !== null || requestedMore.length > 0;
  const own = restored !== null && !asked ? restored : null;
  if (own !== null) {
    patchFilter(own.filter);
    setTab(own.tab);
    sortImpactBy(own.impactSort);
    sortCompareBy(own.compareSort);
  }
  const wanted: Selection =
    own === null
      ? {
          base: requestedBase,
          target: requestedTarget,
          ...(requestedMore.length === 0 ? {} : { more: requestedMore }),
        }
      : own.picked;
  requestedBase = null;
  requestedTarget = null;
  requestedMore = [];
  setPicked(wanted);
  return wanted;
}

/** Forgets what was read, when the screen is left. */
export function resetChange(): void {
  latest += 1;
  defaultPair = null;
  forgetMetrics();
  setScans(null);
  setReleases([]);
  setAnswer(null);
  setFailure(null);
  setNoBase(false);
  setReading(false);
  setPicked(NO_SELECTION);
}
