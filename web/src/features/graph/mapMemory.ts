import { createEffect, createSignal, on } from "solid-js";
import { writeMapLook } from "./address";
import { MAP_VIEW_NAME, VIEW } from "./consts";
import { graphData, graphView } from "./graph";
import type { MapState } from "./useGraphScreen";
import type { View } from "./types";
import { keepView, recall } from "./viewMemory";

/** What the map keeps in the entry of the history: the selected box and the zoom and place of the
 * drawing (ADR 0157). */
interface MapView {
  selected: string | null;
  view: View;
}

/** Keeps the selection and the view of the map, and puts them back once the map is drawn and its
 * size is known, so that they win over the first fit of the view. */
export function useMapMemory(state: MapState): void {
  const remembered = recall<MapView>(MAP_VIEW_NAME);
  const [waiting, setWaiting] = createSignal(true);
  createEffect(
    on([graphData, state.size], () => {
      const data = state.data();
      const project = state.project();
      if (!waiting() || data === null || project === null || state.size().width === 0) {
        return;
      }
      setWaiting(false);
      const back = remembered(project);
      if (back !== null) {
        state.setView(back.view);
        if (back.selected !== null && data.boxes.some((box) => box.name === back.selected)) {
          state.setSelected(back.selected);
        }
      }
    }),
  );
  // The look of the map is in the address while the map is shown; the other views clean it away.
  createEffect(() => {
    if (graphView() === VIEW.map) {
      writeMapLook({ weak: state.weak(), violationsOnly: state.violationsOnly() });
    }
  });
  keepView<MapView>(MAP_VIEW_NAME, state.project, () =>
    waiting() ? null : { selected: state.selected(), view: state.view() },
  );
}
