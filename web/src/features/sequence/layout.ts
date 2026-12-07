import { GEOMETRY as G, NAME_SEPARATORS, PROBABLE, SHOW, STEP, TWICE, type Show } from "./consts";
import { type FrameMap, type PlacedFrame, placeFrames } from "./frameLayout";
import type { CallOut, Participant, SequenceAnswer } from "./types";

/** An arrow with its place: the lifelines it joins and the row it stands in. */
export interface PlacedCall {
  call: CallOut;
  fromX: number;
  toX: number;
  y: number;
  /** The call goes back to the column it leaves: it is drawn as a loop. */
  self: boolean;
  presumed: boolean;
}

/** The thin box on a lifeline while the callee works. */
export interface Bar {
  x: number;
  top: number;
  bottom: number;
}

/** The way back of a call: a dashed arrow from the callee to the caller, drawn when the callee
 * has done its work. Calls inside one class and presumed calls (not followed) have none. */
export interface PlacedReturn {
  /** The number of the call it answers. */
  number: number;
  fromX: number;
  toX: number;
  y: number;
}

/** One row of the diagram: a call or the return of a call. */
export type Step =
  | { kind: typeof STEP.call; call: PlacedCall }
  | { kind: typeof STEP.back; back: PlacedReturn; call: PlacedCall };

export interface Placed {
  width: number;
  height: number;
  /** The x of the middle of each column. */
  centres: number[];
  participants: Participant[];
  calls: PlacedCall[];
  returns: PlacedReturn[];
  /** The calls and returns in the order of the rows. */
  steps: Step[];
  /** The frames of loops and branches around runs of calls. */
  frames: PlacedFrame[];
  bars: Bar[];
}

/** Whether a call is presumed: the resolver is not sure about it. */
export function isPresumed(call: CallOut): boolean {
  return call.confidence === PROBABLE;
}

/** The calls that the choice shows. */
export function shownCalls(answer: SequenceAnswer, show: Show): CallOut[] {
  return answer.calls.filter((call) => show === SHOW.all || !isPresumed(call));
}

/** The short name of a symbol: what follows its last separator. */
export function shortName(qualified: string): string {
  const parts = qualified.split(NAME_SEPARATORS);
  return parts[parts.length - 1] ?? qualified;
}

/** The end of a text, with a mark in front if the beginning was cut: the end of a path is what tells. */
export function clipStart(text: string, limit: number, mark: string): string {
  return text.length > limit ? mark + text.slice(text.length - limit + mark.length) : text;
}

/** The beginning of a text, with a mark at the end if the rest was cut. */
export function clipEnd(text: string, limit: number, mark: string): string {
  return text.length > limit ? text.slice(0, limit - mark.length) + mark : text;
}

/** No function has frames: the picture without the flows. */
const NO_FRAMES: FrameMap = new Map();

/** Whether a call gets an arrow back: it goes to another column and it is certain. */
function answers(one: PlacedCall): boolean {
  return !one.self && !one.presumed;
}

/** The rows of the diagram: the calls in order, and after the last call nested in a call its
 * return. A bar of a call runs from its row to the last row before the next call that is not
 * nested in it. */
function rowsOf(calls: PlacedCall[]): { steps: Step[]; ends: number[] } {
  const steps: Step[] = [];
  const ends: number[] = calls.map(() => 0);
  const open: number[] = [];
  const y = () => G.firstRow + steps.length * G.rowStep;
  const close = (at: number) => {
    const one = calls[at];
    if (one && answers(one)) {
      steps.push({
        kind: STEP.back,
        call: one,
        back: { number: one.call.number, fromX: one.toX, toX: one.fromX, y: y() },
      });
    }
    ends[at] = steps.length - 1;
  };
  calls.forEach((one, at) => {
    while (
      open.length > 0 &&
      (calls[open[open.length - 1] ?? 0]?.call.depth ?? 0) >= one.call.depth
    ) {
      close(open.pop() ?? 0);
    }
    one.y = y();
    steps.push({ kind: STEP.call, call: one });
    open.push(at);
  });
  while (open.length > 0) {
    close(open.pop() ?? 0);
  }
  return { steps, ends };
}

/** The activation bars: one for the start over the whole diagram, one for each call from its row
 * to the row where it ends. */
function barsOf(calls: PlacedCall[], ends: number[], bottom: number): Bar[] {
  const first = calls[0];
  const bars: Bar[] = first
    ? [{ x: first.fromX, top: G.firstRow - G.rowStep / TWICE, bottom }]
    : [];
  calls.forEach((placed, at) => {
    const reach = G.firstRow + (ends[at] ?? 0) * G.rowStep;
    bars.push({ x: placed.toX, top: placed.y, bottom: reach + G.nest });
  });
  return bars;
}

/** Gives the columns and the arrows their places. A column no shown call touches is dropped. */
export function place(answer: SequenceAnswer, show: Show, frames: FrameMap = NO_FRAMES): Placed {
  const calls = shownCalls(answer, show);
  const used = new Set<number>([0]);
  calls.forEach((call) => {
    used.add(call.from);
    used.add(call.to);
  });
  const order = [...used].sort((a, b) => a - b);
  const slot = new Map(order.map((index, at) => [index, at] as const));
  const centres = order.map((_, at) => G.margin + G.headWidth / TWICE + at * G.columnStep);
  const x = (index: number) => centres[slot.get(index) ?? 0] ?? 0;
  const placed: PlacedCall[] = calls.map((call) => ({
    call: { ...call, from: slot.get(call.from) ?? 0, to: slot.get(call.to) ?? 0 },
    fromX: x(call.from),
    toX: x(call.to),
    y: 0,
    self: call.from === call.to,
    presumed: isPresumed(call),
  }));
  const { steps, ends } = rowsOf(placed);
  const bottom = G.firstRow + Math.max(steps.length, 1) * G.rowStep;
  return {
    width:
      (centres[centres.length - 1] ?? 0) + G.headWidth / TWICE + G.margin + G.labelWidth / TWICE,
    height: bottom + G.tail,
    centres,
    participants: order
      .map((index) => answer.participants[index])
      .filter((one) => one !== undefined),
    calls: placed,
    returns: steps.flatMap((step) => (step.kind === STEP.back ? [step.back] : [])),
    steps,
    frames: placeFrames(placed, ends, frames),
    bars: barsOf(placed, ends, bottom),
  };
}
