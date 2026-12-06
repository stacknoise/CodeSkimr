import { GEOMETRY as G, NAME_SEPARATORS, PROBABLE, SHOW, TWICE, type Show } from "./consts";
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

export interface Placed {
  width: number;
  height: number;
  /** The x of the middle of each column. */
  centres: number[];
  participants: Participant[];
  calls: PlacedCall[];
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

/** The activation bars: one for the start over the whole diagram, one for each call from its row
 * to the row of the last call nested in it. */
function barsOf(calls: PlacedCall[], centres: number[], bottom: number): Bar[] {
  const first = calls[0];
  const bars: Bar[] = first
    ? [{ x: first.fromX, top: G.firstRow - G.rowStep / TWICE, bottom }]
    : [];
  calls.forEach((placed, at) => {
    let last = at;
    while (calls[last + 1] && (calls[last + 1]?.call.depth ?? 0) > placed.call.depth) {
      last += 1;
    }
    const reach = calls[last]?.y ?? placed.y;
    bars.push({
      x: centres[placed.call.to] ?? placed.toX,
      top: placed.y,
      bottom: reach + (last === at ? G.rowStep / TWICE : G.rowStep / TWICE),
    });
  });
  return bars;
}

/** Gives the columns and the arrows their places. A column no shown call touches is dropped. */
export function place(answer: SequenceAnswer, show: Show): Placed {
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
  const placed: PlacedCall[] = calls.map((call, at) => ({
    call: { ...call, from: slot.get(call.from) ?? 0, to: slot.get(call.to) ?? 0 },
    fromX: x(call.from),
    toX: x(call.to),
    y: G.firstRow + at * G.rowStep,
    self: call.from === call.to,
    presumed: isPresumed(call),
  }));
  const bottom = G.firstRow + Math.max(calls.length, 1) * G.rowStep;
  return {
    width:
      (centres[centres.length - 1] ?? 0) + G.headWidth / TWICE + G.margin + G.labelWidth / TWICE,
    height: bottom + G.tail,
    centres,
    participants: order
      .map((index) => answer.participants[index])
      .filter((one) => one !== undefined),
    calls: placed,
    bars: barsOf(placed, centres, bottom),
  };
}
