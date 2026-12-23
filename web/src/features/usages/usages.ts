import { createSignal } from "solid-js";
import type { SortState } from "../../shared/table/sort";
import { navigate } from "../../app/router";
import { EXPLORER_ROUTE } from "../../app/consts";
import { runCommand } from "../../shared/api/commands";
import {
  clearOrigin,
  focusProject,
  focusSymbol,
  requestFocus,
  setFocusSymbol,
  type TypeFocus,
} from "../../shared/navigation/navigation";
import { SLOW_LOAD_DELAY_MS } from "../../shared/ui/consts";
import { MODULE_KIND } from "../annotations/consts";
import { COMMAND, TYPE_KINDS } from "../explorer/consts";
import { failed, type Failure } from "../explorer/failure";
import type { SymbolInfo } from "../explorer/types";
import {
  DEFAULT_DEPTH,
  DEFAULT_SHOW_TESTS,
  LOCATE_COMMAND,
  NO_HIT,
  USAGES_CODE_COMMAND,
  USAGES_COMMAND,
  WAY,
  type Way,
} from "./consts";
import { CERTAINTY, type Certainty } from "../../shared/certainty/consts";
import { codeByPlace, depthsUpTo } from "./hits";
import type { CodeAnswer, Place, UsagesAnswer } from "./types";

const [way, setWay] = createSignal<Way>(WAY.both);
const [depth, setDepth] = createSignal(DEFAULT_DEPTH);
const [showTests, setShowTests] = createSignal(DEFAULT_SHOW_TESTS);
const [answer, setAnswer] = createSignal<UsagesAnswer | null>(null);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [loading, setLoading] = createSignal(false);
const [selected, setSelected] = createSignal(NO_HIT);
const [preview, setPreview] = createSignal<UsagesAnswer | null>(null);
const [filter, setFilter] = createSignal("");
const [code, setCode] = createSignal<Map<string, string>>(new Map());

/** Counts the questions asked; the answer to an earlier one is dropped. */
let generation = 0;
/** Stops the question that is still open when the next one is asked, so that the browser does not
 * keep a connection for an answer nobody reads. */
let asking: AbortController | null = null;
/** The project the answer on the screen belongs to. */
let answered: number | null = null;

function askAgain(): AbortSignal {
  asking?.abort();
  asking = new AbortController();
  return asking.signal;
}

/** Takes the answer of another symbol off the screen once the new one takes long: a quick answer
 * replaces it without a flicker, a slow one must not look like the answer. */
function hideOldAnswerWhenSlow(symbol: number, mine: number): ReturnType<typeof setTimeout> {
  return setTimeout(() => {
    if (mine === generation && answer()?.symbol.id !== symbol) {
      setAnswer(null);
    }
  }, SLOW_LOAD_DELAY_MS);
}

/** The symbol the screen shows, `null` until one is chosen. */
export { focusProject, focusSymbol };
/** The directions, the depth and the tests flag of the toolbar. */
export const direction = way;
export const setDirection = setWay;
export const walkDepth = depth;
const [depthLimit, setDepthLimit] = createSignal<number | null>(null);
/** The depths the toolbar offers; the export holds only one step and limits them. */
export const depthChoices = () => depthsUpTo(depthLimit());
export const limitDepths = setDepthLimit;
export const setWalkDepth = setDepth;
export const testsShown = showTests;
export const setTestsShown = setShowTests;
/** The last answer, `null` until it has been read. */
export const usagesAnswer = answer;
/** Why the last read failed. */
export const usagesFailure = failure;
export const usagesLoading = loading;
/** Index of the selected hit of the list, `NO_HIT` if none is. */
export const selectedHit = selected;
export const setSelectedHit = setSelected;
/** The code lines of the hits by place; empty until read, or if the code cannot be read. */
export const hitCode = code;

/** Which hits the list shows by their certainty (ADR 0171). Not part of the question to the
 * server: the list is narrowed in the browser, so no read is needed. */
const [certainty, setCertainty] = createSignal<Certainty>(CERTAINTY.all);
export const certaintyChoice = certainty;
export const setCertaintyChoice = setCertainty;

/** How the hit list is sorted by a press on a column head; `null` keeps the order of the answer. */
const [hitSortState, setHitSortState] = createSignal<SortState | null>(null);
export const hitSort = hitSortState;
export const setHitSort = setHitSortState;

/** The text the hit list is filtered by. */
export const hitFilter = filter;
export const setHitFilter = setFilter;

/** The answer for the symbol a single click on a card picked, `null` if none is picked. The side
 * panel shows it instead of the answer of the focus. */
export const previewAnswer = preview;

/** Counts the previews asked; an earlier one is dropped. */
let previewGeneration = 0;

/** Forgets the picked symbol, so that the side panel shows the focus again. */
export function clearPreview(): void {
  previewGeneration += 1;
  setPreview(null);
  setSelected(NO_HIT);
}

/** Reads the usages of the picked symbol for the side panel; the graph stays as it is. */
export async function loadPreview(project: number, symbol: number): Promise<void> {
  previewGeneration += 1;
  const mine = previewGeneration;
  try {
    const read = await runCommand<UsagesAnswer>(USAGES_COMMAND, {
      project,
      symbol,
      way: way(),
      depth: depth(),
      include_tests: showTests(),
    });
    if (mine === previewGeneration) {
      setPreview(read);
      setSelected(NO_HIT);
    }
  } catch {
    // The side panel keeps showing what it showed.
  }
}

/** True while the focus moves to the new id of the same symbol after a scan: the reading stays
 * quiet and the certainty choice stays. */
let following = false;

/** Whether the focus change that is being handled is the follow-up of a scan. */
export const followingScan = (): boolean => following;
/** Ends the follow-up once the reading of the new id has started. */
export const endFollowing = (): void => {
  following = false;
};

/** Reads the usages again after a scan: the symbol is looked up by its qualified name, because a
 * scan gives the symbols of an edited file new ids (ADR 0086). The answer on screen stays until the
 * new one is there; a symbol that the scan removed leaves it as it was (ADR 0275). */
export async function refreshUsages(project: number): Promise<void> {
  const shown = answer();
  const symbol = focusSymbol();
  if (shown === null || symbol === null) {
    return;
  }
  try {
    const found = await runCommand<{ symbol: { id: number } | null }>(LOCATE_COMMAND, {
      project,
      name: shown.symbol.qualified_name,
    });
    if (found.symbol === null) {
      return;
    }
    if (found.symbol.id === symbol) {
      await loadUsages(project, symbol, true);
    } else {
      following = true;
      setFocusSymbol(found.symbol.id);
    }
  } catch {
    // What is shown is still right for the user; the next scan tries again.
  }
}

/** The question to the server for `symbol` with the settings of the toolbar. */
function toolbarInput(project: number, symbol: number): Record<string, unknown> {
  return { project, symbol, way: way(), depth: depth(), include_tests: showTests() };
}

/** Reads the usages of `symbol` with the settings of the toolbar. */
export async function loadUsages(project: number, symbol: number, quiet = false): Promise<void> {
  generation += 1;
  const mine = generation;
  if (!quiet) {
    clearPreview();
  }
  setLoading(true);
  setFailure(null);
  if (answered !== project) {
    setAnswer(null);
    setCode(new Map());
  }
  answered = project;
  const signal = askAgain();
  const slow = quiet ? undefined : hideOldAnswerWhenSlow(symbol, mine);
  const input = toolbarInput(project, symbol);
  try {
    const read = await runCommand<UsagesAnswer>(USAGES_COMMAND, input, signal);
    if (mine === generation) {
      if (!quiet) {
        setSelected(NO_HIT);
      }
      setCode(new Map());
      setAnswer(read);
      void loadCode(input, mine, signal);
    }
  } catch (error) {
    if (mine === generation && !quiet) {
      setAnswer(null);
      setFailure(failed(error));
    }
  } finally {
    clearTimeout(slow);
    if (mine === generation) {
      setLoading(false);
    }
  }
}

/** Reads the code lines of the hits after the list is shown. They are an addition: if the code
 * cannot be read (a Git project, a missing right) the list keeps the file and line. */
async function loadCode(
  input: Record<string, unknown>,
  mine: number,
  signal: AbortSignal,
): Promise<void> {
  try {
    const read = await runCommand<CodeAnswer>(USAGES_CODE_COMMAND, input, signal);
    if (mine === generation) {
      setCode(codeByPlace(read.lines));
    }
  } catch {
    // The hit list stays as it is.
  }
}

/** Forgets the symbol and the answer, so a screen opened later does not show another project's
 * usages. */
export function clearUsages(): void {
  generation += 1;
  asking?.abort();
  asking = null;
  answered = null;
  clearPreview();
  setFocusSymbol(null);
  clearOrigin();
  setAnswer(null);
  setCode(new Map());
  setFilter("");
  setFailure(null);
  setLoading(false);
}

/** What holds members in the tree of the explorer: a type, or the module of a file that has
 * functions of its own (Python, Rust, TypeScript, C). A function of a module opens in its module,
 * not as a row of its own, which the tree does not have. */
const HOLDER_KINDS: readonly string[] = [...TYPE_KINDS, MODULE_KIND];

/** The line of a place for the focus, nothing if it has none. */
function lineOf(place: Place): { line: number } | Record<string, never> {
  return place.line === undefined || place.line === null ? {} : { line: place.line };
}

/** Shows the symbol in the explorer: a type or a module itself, a member within the type or module
 * that holds it. The holder of a member comes from the breadcrumb of the symbol. */
export async function openInExplorer(project: number, place: Place): Promise<void> {
  if (HOLDER_KINDS.includes(place.kind)) {
    requestFocus({ type: place.id, member: null, kind: null, ...lineOf(place) });
  } else {
    const info = await runCommand<SymbolInfo>(COMMAND.symbol, { project, symbol: place.id });
    const holder = [...info.breadcrumb]
      .reverse()
      .find((crumb) => HOLDER_KINDS.includes(crumb.kind));
    const owner = holder?.id ?? place.id;
    requestFocus({
      type: owner,
      member: owner === place.id ? null : place.id,
      kind: place.kind,
      ...lineOf(place),
    });
  }
  navigate(EXPLORER_ROUTE.path);
}

/** Shows the exact place the user left the explorer from: the table of the members of a type, or
 * one member. */
export function openPlaceInExplorer(place: TypeFocus): void {
  requestFocus(place);
  navigate(EXPLORER_ROUTE.path);
}

/** Shows the symbol the user came from in the explorer, as the way back of the usages screen. */
export async function openOriginInExplorer(project: number, symbol: number): Promise<void> {
  const info = await runCommand<SymbolInfo>(COMMAND.symbol, { project, symbol });
  await openInExplorer(project, {
    id: info.id,
    qualified_name: info.qualified_name,
    kind: info.kind,
    layer: info.layer,
  });
}
