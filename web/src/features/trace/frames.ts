import { STATUS } from "./consts";
import type { TraceFrame, TraceSymbol } from "./types";

/** The frames from the entry to the failure: a stack trace lists the newest call first, and the way
 * of the error is read from the entry down (mock 155a). */
export function listOrder(frames: readonly TraceFrame[]): TraceFrame[] {
  return [...frames].reverse();
}

/** Whether the frame was found in the project. */
export function isFound(frame: TraceFrame): boolean {
  return frame.status === STATUS.sure || frame.status === STATUS.probable;
}

/** How many frames were found in the project. */
export function foundCount(frames: readonly TraceFrame[]): number {
  return frames.filter(isFound).length;
}

/** The frame the error comes from in the project: the newest frame that has code there. The one
 * the screen opens with. */
export function originOf(frames: readonly TraceFrame[]): TraceFrame | null {
  return (
    frames.find((frame) => isFound(frame)) ??
    frames.find((frame) => frame.status === STATUS.choice) ??
    null
  );
}

/** The symbol whose code the frame shows: its own, or the candidate that was chosen. */
export function symbolOf(frame: TraceFrame, chosen: number | null): TraceSymbol | null {
  if (frame.symbol !== null) {
    return frame.symbol;
  }
  return frame.candidates.find((candidate) => candidate.id === chosen) ?? null;
}

/** The line to mark, counted from 1: only a line of the trace that lies in the symbol. */
export function markedLine(frame: TraceFrame): number | null {
  return frame.line !== null && frame.line_in_symbol ? frame.line : null;
}

/** The place that moves the selection by one step in the list, kept inside the list. */
export function stepped(current: number, step: number, length: number): number {
  return Math.min(Math.max(current + step, 0), Math.max(length - 1, 0));
}

/** The frame that called the given one: the next one in the text, where the newest call comes
 * first. `null` for the last frame. */
export function callerOf(frames: readonly TraceFrame[], frame: TraceFrame): TraceFrame | null {
  return frames.find((other) => other.index === frame.index + 1) ?? null;
}
