import { createEffect, createMemo, createSignal, on, onCleanup, onMount } from "solid-js";
import { EXPLORER_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { activeProject, openProject } from "../../shared/project/active";
import { isTyping, useKeydown } from "../../shared/keys/keydown";
import { loadSummary } from "../annotations/store";
import { typeChosenIn } from "../explorer/explorer";
import { requestFocus, type Focus } from "../../shared/navigation/navigation";
import { refreshProjects } from "../projects/projects";
import { KEY, LEVEL } from "./consts";
import {
  clearOtherViewParts,
  hasGraphAddress,
  readGraphAddress,
  readMapLook,
  writeGraphAddress,
} from "./address";
import {
  applyGraphAddress,
  graphAddress,
  graphData,
  graphDepth,
  graphFocus,
  graphLevel,
  graphView,
  graphNamespace,
  filesWanted,
  graphMarks,
  loadGraph,
  takeLiveReload,
  resetGraph,
  setGraphFocus,
  setGraphLevel,
  setGraphNamespace,
  wantedLayer,
  wantLayer,
} from "./graph";
import { useMapMemory } from "./mapMemory";
import { usePlacesMemory } from "./placesMemory";
import type { Size, View } from "./types";
import { useLiveRefresh } from "../../shared/live/refresh";
import { fit } from "./viewport";

/** The state of the screen: selection, filters, view and the drawn data. */
export function useMapState() {
  const [selected, setSelected] = createSignal<string | null>(null);
  const look = readMapLook();
  const [weak, setWeak] = createSignal(look.weak);
  const [violationsOnly, setViolationsOnly] = createSignal(look.violationsOnly);
  // No violation is derived on the namespace level, so the filter only acts on the layer level.
  const filtering = () => violationsOnly() && graphLevel() === LEVEL.layers;
  const [view, setView] = createSignal<View>({ scale: 1, x: 0, y: 0 });
  const [size, setSize] = createSignal<Size>({ width: 0, height: 0 });
  const project = createMemo(() => activeProject());
  const data = () => {
    const loaded = graphData();
    return loaded && loaded.boxes.length > 0 ? loaded : null;
  };
  const fitView = () => {
    const current = data();
    if (current) {
      setView(fit(current, size()));
    }
  };
  return {
    selected,
    setSelected,
    weak,
    setWeak,
    violationsOnly,
    setViolationsOnly,
    filtering,
    view,
    setView,
    size,
    setSize,
    project,
    data,
    fitView,
  };
}

/** The state of the screen as the hooks and components share it. */
export type MapState = ReturnType<typeof useMapState>;

/** The critical marks: the counters of the annotations are read once for each snapshot. */
function useSummary(project: () => number | null): void {
  createEffect(() => {
    const id = project();
    const snapshot = graphData()?.snapshot ?? null;
    if (id !== null) {
      void loadSummary(id, snapshot);
    }
  });
}

/** Forgets the map when the project changes. When the page opens, the question of the address (if it
 * has one) is put back after that, so that the way back finds the page as it was (ADR 0157). */
function useProjectReset(state: MapState): void {
  const { project, setSelected } = state;
  let starting = true;
  createEffect(
    on(project, (id) => {
      resetGraph();
      if (starting && hasGraphAddress()) {
        // Coming back to the page (or opening a link): the address holds the question (ADR 0157).
        applyGraphAddress(readGraphAddress());
      }
      starting = false;
      setSelected(null);
      if (id !== null) {
        void loadGraph(id);
      }
    }),
  );
}

/** Fits the map into the page when it is loaded or the page is resized. A map that a scan changed
 * keeps the view the user has put it in. */
function useFitView(state: MapState): void {
  const { size, fitView } = state;
  createEffect(
    on([() => graphData()?.snapshot, size], ([snapshot], before) => {
      if (before?.[0] !== snapshot && takeLiveReload()) {
        return;
      }
      fitView();
    }),
  );
}

/** Loads the graph for the project and keeps the view and the selection in step with it. */
export function useGraphLoading(state: MapState): void {
  const { project, setSelected } = state;
  onMount(() => void refreshProjects());
  onCleanup(() => wantLayer(null));
  useProjectReset(state);
  createEffect(() => writeGraphAddress(graphAddress()));
  createEffect(on(graphView, clearOtherViewParts, { defer: true }));
  useFitView(state);
  useLiveRefresh(project, (id) => loadGraph(id, true));
  onCleanup(graphMarks.clear);
  useSummary(project);
  useMapMemory(state);
  usePlacesMemory();
  // On the type and namespace levels the one in the middle is selected,
  // so the panel shows what surrounds it.
  createEffect(on(graphData, (loaded) => loaded?.focus && setSelected(loaded.focus.name)));
  createEffect(() => {
    const layer = wantedLayer();
    const known = graphData()?.boxes.some((box) => box.name === layer);
    if (layer !== null && known) {
      setSelected(layer);
      wantLayer(null);
    }
  });
  createEffect(
    on(
      [graphLevel, graphDepth, graphFocus, graphNamespace, filesWanted],
      () => {
        const id = project();
        if (id !== null) {
          setSelected(null);
          void loadGraph(id);
        }
      },
      { defer: true },
    ),
  );
}

function isButton(target: EventTarget | null): boolean {
  return target instanceof HTMLElement && target.tagName === "BUTTON";
}

/** The type of the selected box on the type level, `null` elsewhere. */
function selectedTypeOf(state: MapState): number | null | undefined {
  const name = state.selected();
  return graphLevel() === LEVEL.types
    ? state.data()?.boxes.find((box) => box.name === name)?.symbol
    : null;
}

/** Puts a box in the middle of the map: a namespace on the namespace level, a type on the type
 * level. */
function useFocusActions(state: MapState) {
  const { data } = state;
  const focusBox = (name: string) => {
    const symbol = data()?.boxes.find((box) => box.name === name)?.symbol;
    if (graphLevel() === LEVEL.namespaces) {
      setGraphNamespace(name);
    } else if (graphLevel() === LEVEL.types && symbol !== null && symbol !== undefined) {
      setGraphFocus(symbol);
    }
  };
  const focusType = () => {
    const chosen = typeChosenIn(state.project());
    if (chosen !== null) {
      setGraphFocus(chosen);
      setGraphLevel(LEVEL.types);
    }
  };
  return { focusType, focusBox };
}

/** Where the explorer goes for the selected box: the type, the namespace or the layer, by the level
 * of the map. `null` without a selection. */
function explorerFocus(state: MapState): Focus | null {
  const name = state.selected();
  const type = selectedTypeOf(state);
  if (type !== null && type !== undefined) {
    return { type, member: null, kind: null };
  }
  if (name === null) {
    return null;
  }
  return graphLevel() === LEVEL.namespaces ? { namespace: name } : { layer: name };
}

/** What the screen does with the selected box: open it in the explorer, make it the focus. */
export function useSelectionActions(state: MapState) {
  const { project } = state;
  const openExplorer = () => {
    const id = project();
    if (id !== null) {
      const focus = explorerFocus(state);
      if (focus !== null) {
        requestFocus(focus);
      }
      openProject(id);
      navigate(EXPLORER_ROUTE.path);
    }
  };
  return { openExplorer, ...useFocusActions(state) };
}

/** The keys of the screen: fit the view and open the selection. */
export function useGraphKeys(state: MapState, openExplorer: () => void): void {
  useKeydown((event) => {
    if (event.ctrlKey || event.altKey || event.metaKey || isTyping(event.target)) {
      return;
    }
    if (event.key.toLowerCase() === KEY.fit) {
      state.fitView();
    } else if (event.key === KEY.open && state.selected() !== null && !isButton(event.target)) {
      openExplorer();
    }
  });
}
