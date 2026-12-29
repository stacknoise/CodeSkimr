import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import type { SymbolInfo } from "../explorer/types";
import {
  CALLS_IN_FLIGHT,
  COMMAND,
  DIAGRAM_FRAME_LIMIT,
  SETTLED_OK,
  VIEW,
  type TraceView,
} from "./consts";
import { isFound, listOrder } from "./frames";
import { settledLimited } from "./limited";
import type { TraceFrame } from "./types";

const [view, setView] = createSignal<TraceView>(VIEW.list);
const [layers, setLayers] = createSignal<ReadonlyMap<number, string | null>>(new Map());
let reading = 0;

/** The view of the result: the list of the frames or the diagram by layer. */
export const traceView = view;
export const setTraceView = setView;
/** The layer of each frame found in the project, by the index of the frame; `null` for none. */
export const frameLayers = layers;

/** Reads the layer of every frame that was found, so that the diagram can sort them. The first
 * frames from the entry are read, the rest keeps no layer; a failed read leaves the frame without. */
export async function loadLayers(project: number, frames: readonly TraceFrame[]): Promise<void> {
  const mine = ++reading;
  const wanted = listOrder(frames)
    .filter((frame) => isFound(frame) && frame.symbol !== null)
    .slice(0, DIAGRAM_FRAME_LIMIT);
  const settled = await settledLimited(wanted, CALLS_IN_FLIGHT, (frame) =>
    runCommand<SymbolInfo>(COMMAND.symbol, { project, symbol: frame.symbol?.id }),
  );
  if (mine !== reading) {
    return;
  }
  setLayers(
    new Map(
      wanted.map((frame, at) => {
        const read = settled[at];
        return [frame.index, read?.status === SETTLED_OK ? read.value.layer : null] as const;
      }),
    ),
  );
}

/** Forgets the layers and goes back to the list. */
export function forgetDiagram(): void {
  reading += 1;
  setLayers(new Map());
  setView(VIEW.list);
}
