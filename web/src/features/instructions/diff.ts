import { NEWLINE } from "./consts";

/** One line of a text and whether the other text lacks it. */
export interface DiffLine {
  text: string;
  /** The other version does not have this line. */
  changed: boolean;
}

/** The lines of `text`, each marked when `other` has no line like it. It compares line by line
 * without looking at the order: two versions that were edited at the same time show which lines
 * only one of them has, which is what a person decides on. */
export function markLines(text: string, other: string): DiffLine[] {
  const known = new Set(other.split(NEWLINE));
  return text.split(NEWLINE).map((line) => ({ text: line, changed: !known.has(line) }));
}
