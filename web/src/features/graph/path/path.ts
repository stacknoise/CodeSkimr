import { createSignal } from "solid-js";
import { GRAPH_ROUTE } from "../../../app/consts";
import { navigate } from "../../../app/router";
import { runCommand } from "../../../shared/api/commands";
import { t } from "../../../shared/i18n/i18n";
import { I18N_KEYS } from "../../../shared/i18n/keys";
import { activeProject } from "../../../shared/project/active";
import { failed, type Failure } from "../../explorer/failure";
import { openSearchToPick } from "../../search/search";
import { setGraphView } from "../graph";
import { VIEW } from "../consts";
import {
  COMMAND,
  DEFAULT_DEPTH,
  DEFAULT_PATHS,
  END,
  FIRST,
  SHOWN,
  type End,
  type Shown,
} from "./consts";
import type { PathAnswer, PathEnd } from "./types";

const [from, setFrom] = createSignal<PathEnd | null>(null);
const [to, setTo] = createSignal<PathEnd | null>(null);
const [answer, setAnswer] = createSignal<PathAnswer | null>(null);
const [busy, setBusy] = createSignal(false);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [depth, setDepth] = createSignal(DEFAULT_DEPTH);
const [paths, setPaths] = createSignal(DEFAULT_PATHS);
const [tests, setTests] = createSignal(false);
const [chosen, setChosen] = createSignal(FIRST);
const [shown, setShown] = createSignal<Shown>(SHOWN.list);
/** Counts the searches, so that the answer of an earlier one is dropped. */
let latest = 0;

/** The symbols the path leads from and to, `null` for an end that is not chosen yet. */
export const pathFrom = from;
export const pathTo = to;
/** The answer of the last search, `null` while there is none. */
export const pathAnswer = answer;
export const pathBusy = busy;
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
  setAnswer(null);
  setFailure(null);
  setBusy(false);
  setChosen(FIRST);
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
    const read = await runCommand<PathAnswer>(COMMAND, {
      project,
      from: start.id,
      to: target.id,
      depth: depth(),
      paths: paths(),
      include_tests: tests(),
    });
    if (mine === latest) {
      setAnswer(read);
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

/** Sets one end of the path; the answer of the old ends is dropped. */
export function setEnd(end: End, symbol: PathEnd | null): void {
  (end === END.from ? setFrom : setTo)(symbol);
  clearPath();
}

/** Swaps start and target. */
export function swapEnds(): void {
  const old = { from: from(), to: to() };
  setFrom(old.to);
  setTo(old.from);
  clearPath();
}

/** Opens the search to pick the symbol of one end. */
export function pickEnd(end: End): void {
  openSearchToPick({
    title: t(end === END.from ? I18N_KEYS.CALLPATH_PICK_FROM : I18N_KEYS.CALLPATH_PICK_TO),
    onPick: (hit) => setEnd(end, { id: hit.id, name: hit.qualified_name }),
  });
}

/** The action of the explorer: fills one end with the shown symbol and opens the page. The other
 * end stays as it is; the page asks for it if it is missing. */
export function startPath(end: End, symbol: PathEnd): void {
  setEnd(end, symbol);
  setGraphView(VIEW.path);
  navigate(GRAPH_ROUTE.path);
}
