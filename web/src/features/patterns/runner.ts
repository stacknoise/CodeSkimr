import { KIND, NO_TEXT, type LineKind } from "./consts";
import type { Lesson } from "./types";

/** One line of the result of running the example. */
export interface TryoutLine {
  kind: LineKind;
  name: string;
  text: string;
}

/** What running the example does: every part that is on does its work, every part that is off is
 * named as skipped. Nothing is executed; the lesson file lists the text of each part. */
export function runTryout(lesson: Lesson, on: Record<string, boolean>): TryoutLine[] {
  return lesson.tryout.parts.map((part) =>
    on[part.id] === true
      ? { kind: KIND.ran, name: part.name, text: part.log }
      : { kind: KIND.skipped, name: part.name, text: NO_TEXT },
  );
}

/** The switches a lesson starts with. */
export function startingParts(lesson: Lesson): Record<string, boolean> {
  return Object.fromEntries(lesson.tryout.parts.map((part) => [part.id, part.on]));
}

/** `true` if no part is on, so running the example does nothing. */
export function nothingRuns(lines: readonly TryoutLine[]): boolean {
  return lines.every((line) => line.kind === KIND.skipped);
}
