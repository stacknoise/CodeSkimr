import { FRAME, GEOMETRY as G, NONE, TWICE } from "./consts";
import type { Frame } from "./frames";
import type { PlacedCall } from "./layout";

/** The frames of the functions in the picture, by the id of the function. */
export type FrameMap = ReadonlyMap<number, Frame[]>;

/** A frame with its place: the rectangle around a run of calls. */
export interface PlacedFrame {
  kind: (typeof FRAME)[keyof typeof FRAME];
  x: number;
  y: number;
  width: number;
  height: number;
}

/** The index of the call that a call is nested in, `NONE` for the calls of the start. */
function parents(calls: PlacedCall[]): number[] {
  const open: number[] = [];
  return calls.map((one, at) => {
    while (
      open.length > 0 &&
      (calls[open[open.length - 1] ?? 0]?.call.depth ?? 0) >= one.call.depth
    ) {
      open.pop();
    }
    const parent = open[open.length - 1] ?? NONE;
    open.push(at);
    return parent;
  });
}

/** The runs of calls of one parent that the same frame holds, each as first and last call. */
function runs(calls: PlacedCall[], family: number[], frame: Frame): Array<[number, number]> {
  const found: Array<[number, number]> = [];
  let current: [number, number] | null = null;
  family.forEach((at) => {
    const line = calls[at]?.call.line ?? NONE;
    if (line >= frame.first && line <= frame.last) {
      current = current === null ? [at, at] : [current[0], at];
    } else if (current !== null) {
      found.push(current);
      current = null;
    }
  });
  return current === null ? found : [...found, current];
}

/** The frames around the calls: for every function in the picture and every walk of it, the run
 * of its calls on the lines of a frame, from the row of the first call to the end of the last. */
export function placeFrames(calls: PlacedCall[], ends: number[], frames: FrameMap): PlacedFrame[] {
  const parent = parents(calls);
  const found: Array<{ kind: Frame["kind"]; first: number; last: number }> = [];
  [...new Set(parent)].forEach((owner) => {
    const family = calls.flatMap((_, at) => (parent[at] === owner ? [at] : []));
    const caller = calls[family[0] ?? 0]?.call.caller.id;
    (frames.get(caller ?? NONE) ?? []).forEach((frame) =>
      runs(calls, family, frame).forEach(([first, last]) =>
        found.push({ kind: frame.kind, first, last }),
      ),
    );
  });
  return found.map((one) => boxOf(calls, ends, found, one));
}

function boxOf(
  calls: PlacedCall[],
  ends: number[],
  all: Array<{ first: number; last: number }>,
  one: { kind: Frame["kind"]; first: number; last: number },
): PlacedFrame {
  const top = (calls[one.first]?.y ?? 0) - G.rowStep / TWICE - G.nest;
  const bottom = G.firstRow + (ends[one.last] ?? 0) * G.rowStep + G.nest * TWICE;
  const touched = calls.filter((c) => c.y >= top && c.y <= bottom);
  const xs = touched.flatMap((c) => [c.fromX, c.toX]);
  const inside = all.filter(
    (other) => other !== one && other.first >= one.first && other.last <= one.last,
  ).length;
  const pad = G.framePad + Math.min(inside, G.frameLevels) * G.nest;
  const left = Math.min(...xs) - pad;
  return {
    kind: one.kind,
    x: left,
    y: top,
    width: Math.max(...xs) + pad - left,
    height: bottom - top,
  };
}
