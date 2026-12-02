import {
  CODE_POINT_END,
  CODE_POINT_START,
  HEX_BASE,
  HEX_WIDTH,
  HINT_PATTERNS,
  INVISIBLE_PATTERN,
  NEWLINE,
  type HintKind,
} from "./consts";
import type { MarkedLine } from "./types";

/** What is marked on one line: every kind whose pattern matches. The marks only point at a line;
 * nothing is removed and nothing is left out of the text. */
export function hintsOf(line: string): HintKind[] {
  return HINT_PATTERNS.filter(({ pattern }) => pattern.test(line)).map(({ kind }) => kind);
}

/** A line with every invisible character spelled out (`<U+200B>`), so that a person sees what the
 * agent would be handed. All other characters stay as they are. */
export function visible(line: string): string {
  return line.replace(
    INVISIBLE_PATTERN,
    (mark) =>
      `${CODE_POINT_START}${(mark.codePointAt(0) ?? 0).toString(HEX_BASE).toUpperCase().padStart(HEX_WIDTH, "0")}${CODE_POINT_END}`,
  );
}

/** The lines of a proposed text, numbered from 1, each with its marks and whether the approved text
 * lacks it. */
export function markedLines(text: string, approved: string): MarkedLine[] {
  const known = new Set(approved.split(NEWLINE));
  return text.split(NEWLINE).map((line, at) => ({
    number: at + 1,
    text: visible(line),
    added: !known.has(line),
    hints: hintsOf(line),
  }));
}

/** The kinds that are marked anywhere in the text, once each, in the order of the patterns. */
export function hintKinds(text: string): HintKind[] {
  const found = new Set(text.split(NEWLINE).flatMap(hintsOf));
  return HINT_PATTERNS.map(({ kind }) => kind).filter((kind) => found.has(kind));
}

/** How many lines the proposal adds and how many lines of the approved text it drops. */
export function changeOf(text: string, approved: string): { added: number; removed: number } {
  const now = new Set(text.split(NEWLINE));
  const before = approved === "" ? [] : approved.split(NEWLINE);
  const was = new Set(before);
  return {
    added: text.split(NEWLINE).filter((line) => !was.has(line)).length,
    removed: before.filter((line) => !now.has(line)).length,
  };
}

/** The lines of the approved text that the proposal drops. */
export function droppedLines(text: string, approved: string): string[] {
  const now = new Set(text.split(NEWLINE));
  return approved === "" ? [] : approved.split(NEWLINE).filter((line) => !now.has(line));
}
