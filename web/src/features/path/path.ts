import { batch, createSignal } from "solid-js";
import { PATH_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { runCommand } from "../../shared/api/commands";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { failed, type Failure } from "../explorer/failure";
import { openSearchToPick } from "../search/search";
import {
  COMMAND,
  DEFAULT_DEPTH,
  REACH_COMMAND,
  REACH_WAY,
  type ReachWay,
  DEFAULT_PATHS,
  END,
  FIRST,
  DEFAULT_SHOWN,
  type End,
  type Shown,
} from "./consts";
import type { Hit } from "../search/types";
import type { PathAnswer, PathEnd, ReachAnswer, ReachItem } from "./types";
import type { PathAddress } from "./address";

const [from, setFrom] = createSignal<PathEnd | null>(null);
const [to, setTo] = createSignal<PathEnd | null>(null);
const [answer, setAnswer] = createSignal<PathAnswer | null>(null);
const [busy, setBusy] = createSignal(false);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [depth, setDepth] = createSignal(DEFAULT_DEPTH);
const [paths, setPaths] = createSignal(DEFAULT_PATHS);
const [tests, setTests] = createSignal(false);
const [chosen, setChosen] = createSignal(FIRST);
const [shown, setShown] = createSignal<Shown>(DEFAULT_SHOWN);
const [reach, setReach] = createSignal<ReachAnswer | null>(null);
const [reachFailed, setReachFailed] = createSignal(false);
const [reverse, setReverse] = createSignal(false);
/** Counts the reads of the symbols a path can lead to or from. */
let latestReach = 0;
/** Counts the searches, so that the answer of an earlier one is dropped. */
let latest = 0;

/** The symbols the path leads from and to, `null` for an end that is not chosen yet. */
export const pathFrom = from;
export const pathTo = to;
/** The answer of the last search, `null` while there is none. */
export const pathAnswer = answer;
export const pathBusy = busy;
/** The symbols the one set end can reach or be reached from, while only one end is set. */
export const pathReach = reach;
export const pathReachFailed = reachFailed;
/** Whether the answer holds no path but the other direction has one. */
export const pathReverse = reverse;
export const pathFailure = failure;
/** The limits of the search and whether test code counts. */
export const pathDepth = depth;
export const setPathDepth = setDepth;
export const pathCount = paths;
export const setPathCount = setPaths;
export const pathTests = tests;
export const setPathTests = setTests;
/** The index of the chosen path in the answer, and the way the paths are shown. */
export const pathChosen = chosen;
export const choosePath = setChosen;
export const pathShown = shown;
export const setPathShown = setShown;

/** Forgets the answer, as when an end changes or the project is left. */
export function clearPath(): void {
  latest += 1;
  setBusy(false);
  setChosen(FIRST);
  setReverse(false);
  setAnswer(null);
  setFailure(null);
}

/** Asks the server for the paths from `start` to `target`. */
function readPaths(project: number, start: PathEnd, target: PathEnd, count: number) {
  return runCommand<PathAnswer>(COMMAND, {
    project,
    from: start.id,
    to: target.id,
    depth: depth(),
    paths: count,
    include_tests: tests(),
  });
}

/** Whether a path exists the other way round: only asked when there is none in the asked
 * direction, so that the page can offer to swap the ends. */
async function readReverse(project: number, start: PathEnd, target: PathEnd): Promise<boolean> {
  try {
    return (await readPaths(project, target, start, FIRST + 1)).routes.length > 0;
  } catch {
    return false;
  }
}

/** Searches the path between the two ends, if both are chosen. */
export async function searchPath(): Promise<void> {
  const project = activeProject();
  const start = from();
  const target = to();
  if (project === null || start === null || target === null) {
    clearPath();
    return;
  }
  const mine = ++latest;
  setBusy(true);
  setFailure(null);
  try {
    const read = await readPaths(project, start, target, paths());
    const other = read.routes.length === 0 && (await readReverse(project, start, target));
    if (mine === latest) {
      setAnswer(read);
      setReverse(other);
      setChosen(FIRST);
    }
  } catch (error) {
    if (mine === latest) {
      setAnswer(null);
      setFailure(failed(error));
    }
  } finally {
    if (mine === latest) {
      setBusy(false);
    }
  }
}

/** Reads the symbols that make a path possible with `symbol`: what it reaches when it is the
 * start, what reaches it when it is the target. */
function readReach(project: number, symbol: PathEnd, way: ReachWay): Promise<ReachAnswer> {
  return runCommand<ReachAnswer>(REACH_COMMAND, {
    project,
    symbol: symbol.id,
    way,
    depth: depth(),
    include_tests: tests(),
  });
}

/** Reads the symbols the one end that is set can reach, or be reached from, while the other end is
 * missing; with both or none set there is nothing to offer. */
export async function loadReach(): Promise<void> {
  const project = activeProject();
  const start = from();
  const target = to();
  const mine = ++latestReach;
  const set = start ?? target;
  if (project === null || set === null || (start !== null && target !== null)) {
    setReach(null);
    setReachFailed(false);
    return;
  }
  setReach(null);
  setReachFailed(false);
  try {
    const read = await readReach(
      project,
      set,
      start === null ? REACH_WAY.backward : REACH_WAY.forward,
    );
    if (mine === latestReach) {
      setReach(read);
    }
  } catch {
    if (mine === latestReach) {
      setReachFailed(true);
    }
  }
}

/** Sets one end of the path; the answer of the old ends is dropped. All in one batch: the search
 * that the page starts at once for the new ends must not be dropped by the clearing after it. An end that is already the
 * other end empties the other one, because a path from a symbol to itself says nothing. */
export function setEnd(end: End, symbol: PathEnd | null): void {
  const [set, setOther, other] = end === END.from ? [setFrom, setTo, to] : [setTo, setFrom, from];
  batch(() => {
    set(symbol);
    if (symbol !== null && other()?.id === symbol.id) {
      setOther(null);
    }
    clearPath();
  });
}

/** Swaps start and target. */
export function swapEnds(): void {
  const old = { from: from(), to: to() };
  batch(() => {
    setFrom(old.to);
    setTo(old.from);
    clearPath();
  });
}

/** A symbol of the list of the reachable ones as a hit of the search, which the dialog lists. */
export function asHit(item: ReachItem, project: number): Hit {
  return {
    id: item.id,
    name: item.name,
    qualified_name: item.qualified_name,
    kind: item.kind,
    path: item.path,
    parent: item.parent,
    project,
    project_name: "",
  };
}

/** Takes a symbol of the list of the reachable ones as the end that is missing. */
export function takeReached(item: ReachItem): void {
  setEnd(from() === null ? END.from : END.to, { id: item.id, name: item.qualified_name });
}

/** The symbols the dialog may offer for `end`: those that make a path possible with the other
 * end, or `undefined` if the other end is not set or cannot be read (the search then offers all
 * symbols). */
async function offered(end: End): Promise<Hit[] | undefined> {
  const project = activeProject();
  const other = end === END.from ? to() : from();
  if (project === null || other === null) {
    return undefined;
  }
  try {
    const way = end === END.from ? REACH_WAY.backward : REACH_WAY.forward;
    const read = await readReach(project, other, way);
    return read.symbols.map((item) => asHit(item, project));
  } catch {
    return undefined;
  }
}

/** Opens the search to pick the symbol of one end; if the other end is set, only the symbols that
 * make a path possible with it can be picked. */
export async function pickEnd(end: End): Promise<void> {
  const candidates = await offered(end);
  openSearchToPick({
    title: t(end === END.from ? I18N_KEYS.CALLPATH_PICK_FROM : I18N_KEYS.CALLPATH_PICK_TO),
    onPick: (hit) => setEnd(end, { id: hit.id, name: hit.qualified_name }),
    candidates,
  });
}

/** The action of the explorer: starts a new question. It fills one end with the shown symbol,
 * empties the other end and opens the page, which offers the symbols that fit the filled end. */
export function startPath(end: End, symbol: PathEnd): void {
  batch(() => {
    setEnd(end === END.from ? END.to : END.from, null);
    setEnd(end, symbol);
  });
  navigate(PATH_ROUTE.path);
}

/** The limits of the search that the address keeps. */
function limitsNow(): Pick<PathAddress, "depth" | "count" | "tests" | "shown"> {
  return { depth: depth(), count: paths(), tests: tests(), shown: shown() };
}

/** The question the page holds now, for the address (ADR 0157): both ends and the limits. */
export function pathAddress(): PathAddress {
  return Object.assign({ from: from(), to: to() }, limitsNow());
}

/** Puts the question of an address into the page, when it opens with one. */
export function applyPathAddress(address: PathAddress): void {
  batch(() => {
    setFrom(address.from);
    setTo(address.to);
    setDepth(address.depth);
    setPaths(address.count);
    setTests(address.tests);
    setShown(address.shown);
    clearPath();
  });
}
