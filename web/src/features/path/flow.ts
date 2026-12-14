import type { PlaceOut } from "../sequence/types";
import { TWICE } from "../sequence/consts";
import { FLOW, NO_LAYER } from "./consts";
import { stepPresumed } from "./model";
import type { RouteOut } from "./types";

/** A box of the flow diagram: one symbol of the path. */
export interface FlowNode {
  place: PlaceOut;
  x: number;
  y: number;
  /** The number of the step that arrives at the box, `null` for the first one. */
  arrival: number | null;
  /** Whether the step that leads to this symbol is presumed; the first symbol is the chosen one. */
  presumed: boolean;
}

/** An arrow of the flow diagram: one step of the path. */
export interface FlowEdge {
  number: number;
  kind: string;
  presumed: boolean;
  fromX: number;
  fromY: number;
  toX: number;
  toY: number;
  /** The other symbols a presumed step may reach, drawn faintly under its target. */
  alternatives: PlaceOut[];
}

/** The picture of one path: lanes, boxes and arrows with their places. */
export interface Flow {
  width: number;
  height: number;
  lanes: { layer: string; y: number }[];
  nodes: FlowNode[];
  edges: FlowEdge[];
}

/** The symbols of a path in order: the start, then the target of each step. */
function chainOf(route: RouteOut): PlaceOut[] {
  const first = route.steps[0];
  return first === undefined ? [] : [first.caller, ...route.steps.map((step) => step.callee)];
}

/** The layers of the chain in the order they are first met; symbols without one share a lane. */
function lanesOf(chain: PlaceOut[]): string[] {
  const layers: string[] = [];
  chain.forEach((place) => {
    const layer = place.layer ?? NO_LAYER;
    if (!layers.includes(layer)) {
      layers.push(layer);
    }
  });
  return layers;
}

/** Lays out one path: the layers become lanes in the order the path meets them, the symbols boxes
 * from left to right, the steps arrows between them. It is pure, so it can be tested. */
export function layoutFlow(route: RouteOut): Flow {
  const chain = chainOf(route);
  const layers = lanesOf(chain);
  const laneY = (lane: number) => FLOW.top + lane * FLOW.laneHeight;
  const middle = (lane: number) => laneY(lane) + (FLOW.laneHeight - FLOW.boxHeight) / TWICE;
  const arrivals = [false, ...route.steps.map(stepPresumed)];
  const nodes = chain.map((place, at) => ({
    place,
    x: FLOW.left + at * FLOW.stepWidth,
    y: middle(layers.indexOf(place.layer ?? NO_LAYER)),
    arrival: at === 0 ? null : at,
    presumed: arrivals[at] ?? false,
  }));
  const edges = route.steps.map((step, at) => {
    const from = nodes[at];
    const to = nodes[at + 1];
    return {
      number: at + 1,
      kind: step.kind,
      presumed: stepPresumed(step),
      fromX: (from?.x ?? 0) + FLOW.boxWidth,
      fromY: (from?.y ?? 0) + FLOW.boxHeight / TWICE,
      toX: to?.x ?? 0,
      toY: (to?.y ?? 0) + FLOW.boxHeight / TWICE,
      alternatives: step.alternatives,
    };
  });
  return {
    width: FLOW.left + Math.max(chain.length - 1, 0) * FLOW.stepWidth + FLOW.boxWidth + FLOW.right,
    height: laneY(layers.length) + FLOW.bottom,
    lanes: layers.map((layer, at) => ({ layer, y: laneY(at) })),
    nodes,
    edges,
  };
}
