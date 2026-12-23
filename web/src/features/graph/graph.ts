import { batch, createSignal } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { ApiError } from "../../shared/api/client";
import { runCommand } from "../../shared/api/commands";
import {
  DEPTH_ALL,
  FILES_COMMAND,
  GRAPH_COMMAND,
  LEVEL,
  SYMBOL_NOT_FOUND,
  MODULES_COMMAND,
  PLACES_COMMAND,
  UNIT,
  VIEW,
  VIEW_LEVEL,
} from "./consts";
import { tooMany } from "../../shared/live/changes";
import { TOO_MANY } from "../../shared/live/consts";
import { createMarks } from "../../shared/live/marks";
import { highlightChanges } from "../../shared/live/preference";
import { graphMarks as changes, reuseGraph } from "./liveGraph";
import type { GraphAddress } from "./address";
import { filesAsModules } from "./files";
import type {
  FilesData,
  GraphData,
  Level,
  ModuleEdge,
  ModulesData,
  ModulesInfo,
  PlacesData,
  Unit,
} from "./types";

const [data, setData] = createSignal<GraphData | null>(null);
/** What the last scan did to the map that is shown; it goes with the screen (ADR 0275). */
export const graphMarks = createMarks();
let liveSnapshot = false;
/** Whether the map that came last was read again after a scan: the view then stays where the user
 * put it. Reading it clears the answer. */
export function takeLiveReload(): boolean {
  const was = liveSnapshot;
  liveSnapshot = false;
  return was;
}
const [failed, setFailed] = createSignal(false);
const [failureCode, setFailureCode] = createSignal<ErrorCode | null>(null);
const [modules, setModules] = createSignal<ModulesInfo | null>(null);
const [level, setLevel] = createSignal<Level>(LEVEL.layers);
const [view, setView] = createSignal<string>(VIEW.map);
const [unit, setUnit] = createSignal<Unit>(UNIT.modules);
const [depth, setDepth] = createSignal(DEPTH_ALL);
const [focus, setFocus] = createSignal<number | null>(null);
const [namespace, setNamespace] = createSignal<string | null>(null);
/** Counts the loads, so that a slow answer for a project that is no longer shown is dropped. */
let latest = 0;

const [wanted, setWanted] = createSignal<string | null>(null);

/** The layer a screen asked to have selected on the map, until the map takes it. */
export const wantedLayer = wanted;

/** Asks the map to select `layer` when it is shown; a name the map does not know is dropped. */
export function wantLayer(layer: string | null): void {
  setWanted(layer);
}

/** The layers of the project that was loaded last, `null` until the first answer. */
export const graphData = data;
/** What the boxes of the map stand for. */
export const graphLevel = level;

/** Chooses what the boxes stand for; the next load asks for it. A view that belongs to another
 * level (the matrix, the picture) gives way to the map, so the switch shows what is drawn. */
export function setGraphLevel(next: Level): void {
  setLevel(next);
  setView((now) => {
    const wanted = VIEW_LEVEL[now] ?? null;
    return wanted === null || wanted === next ? now : VIEW.map;
  });
}
/** The question the page holds now, for the address (ADR 0157). */
export function graphAddress(): GraphAddress {
  return {
    view: view(),
    level: level(),
    unit: unit(),
    depth: depth(),
    focus: focus(),
    namespace: namespace(),
  };
}

/** Puts the question of an address into the signals, when the page opens (ADR 0157). */
export function applyGraphAddress(from: GraphAddress): void {
  setLevel(from.level);
  setView(from.view);
  setUnit(from.unit);
  setDepth(from.depth);
  setFocus(from.focus);
  setNamespace(from.namespace);
}

/** The kind of picture on the dependencies page: the map or the matrix (ADR 0192). */
export const graphView = view;
/** Chooses the picture; the matrix is drawn for the level "modules" only. */
export const setGraphView = setView;
/** What the rows of the matrix and the bundled view stand for (ADR 0193, point 7). */
export const graphUnit = unit;
/** Chooses modules or files; the next load asks for it. */
export const setGraphUnit = setUnit;
/** Whether the picture now asks for the files: the matrix or the bundled view on the file level. */
export const filesWanted = () => view() !== VIEW.map && unit() === UNIT.files;
/** How many segments of a namespace name stay on the namespace level; 0 keeps them all. */
export const graphDepth = depth;
/** Chooses the depth; the next load asks for it. */
export const setGraphDepth = setDepth;
/** The type in the middle of the map on the type level, `null` until one is chosen. */
export const graphFocus = focus;
/** Chooses the type in the middle; the next load asks for it. */
export const setGraphFocus = setFocus;
/** The namespace in the middle of the map on the namespace level, `null` lets the server choose. */
export const graphNamespace = namespace;
/** Chooses the namespace in the middle; the next load asks for it. */
export const setGraphNamespace = setNamespace;
/** The numbers of the level "modules"; `null` on the other levels. */
export const modulesInfo = modules;
/** Whether the last load failed. */
export const graphFailed = failed;
/** The registered code of the failure, if it had one (a lost connection has none). */
export const graphFailureCode = failureCode;

/** The map of one of the levels that `graph.layers` draws. */
async function loadLevel(project: number) {
  const map = await runCommand<GraphData>(GRAPH_COMMAND, {
    project,
    level: level(),
    depth: depth(),
    focus: focus(),
    namespace: namespace(),
  });
  return { map, modules: null };
}

/** The map and the numbers of the level "modules". */
async function loadModules(project: number) {
  const [answer, files] = await Promise.all([
    runCommand<ModulesData>(MODULES_COMMAND, { project, depth: depth() }),
    filesWanted() ? runCommand<FilesData>(FILES_COMMAND, { project, depth: depth() }) : null,
  ]);
  const shown = files === null ? answer : filesAsModules(answer, files);
  return { map: { ...shown, focus: null, unresolved: [], probable: [] }, modules: shown };
}

/** The places of a dependency between two modules, merged to the depth of the map. */
export function loadPlaces(project: number, edge: ModuleEdge): Promise<PlacesData> {
  return runCommand<PlacesData>(PLACES_COMMAND, {
    project,
    from: edge.from,
    to: edge.to,
    depth: depth(),
  });
}

/** The map after a scan: the buttons that did not change stay, what changed is marked. A second
 * signal of the same scan finds nothing new and keeps the marks of the first. */
function showChanges(before: GraphData | null, after: GraphData): GraphData {
  if (before !== null && before.snapshot === after.snapshot) {
    return before;
  }
  if (before === null || !highlightChanges()) {
    return after;
  }
  const marks = changes(before, after);
  graphMarks.replace(
    tooMany(marks, after.boxes.length + after.links.length, TOO_MANY) ? new Map() : marks,
  );
  return reuseGraph(before, after);
}

/** Puts a loaded picture on the screen. One batch: the matrix reads its first state when it
 * opens, so the map and the numbers must arrive together. */
function showPicture(picture: { map: GraphData; modules: ModulesInfo | null }, live: boolean) {
  batch(() => {
    const shown = live ? showChanges(data(), picture.map) : picture.map;
    liveSnapshot = live && shown !== picture.map && shown.snapshot !== data()?.snapshot;
    setData(shown);
    setModules(picture.modules);
    setFailed(false);
  });
}

/** Keeps the failure of a load for the screen; the old map stays. */
function keepFailure(error: unknown): void {
  if (level() === LEVEL.types && error instanceof ApiError && error.code === SYMBOL_NOT_FOUND) {
    // The type is not in this snapshot (a scan replaced it): go back to the layers.
    setFocus(null);
    setLevel(LEVEL.layers);
    return;
  }
  setFailureCode(error instanceof ApiError ? error.code : null);
  setFailed(error instanceof ApiError || error instanceof TypeError);
}

/** Loads the map of a project. A failure is kept for the screen; the old map stays. */
export async function loadGraph(project: number, live = false): Promise<void> {
  if (level() === LEVEL.types && focus() === null) {
    return;
  }
  const mine = ++latest;
  try {
    const picture =
      level() === LEVEL.modules ? await loadModules(project) : await loadLevel(project);
    if (mine === latest) {
      showPicture(picture, live);
    }
  } catch (error) {
    if (mine === latest) {
      keepFailure(error);
    }
  }
}

/** Forgets the map; for tests and when the project changes. The type level needs a focus, which
 * is forgotten too, so the level goes back to the layers. */
export function resetGraph(): void {
  latest += 1;
  graphMarks.clear();
  setData(null);
  setModules(null);
  setFocus(null);
  setNamespace(null);
  setUnit(UNIT.modules);
  setLevel((chosen) => (chosen === LEVEL.types ? LEVEL.layers : chosen));
  setFailed(false);
}
