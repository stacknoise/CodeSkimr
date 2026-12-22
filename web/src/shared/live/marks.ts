import { createSignal } from "solid-js";
import type { Mark } from "./changes";

/** The marks of one screen. They live as long as the screen is open: `clear` when it closes, so
 * that no screen shows marks it earned while another was open (ADR 0275). */
export interface Marks {
  /** The mark of an item, `undefined` if it has none. Reactive. */
  of: (key: string) => Mark | undefined;
  /** The keys of all marked items. Reactive. */
  keys: () => string[];
  /** Whether any item has a mark. Reactive. */
  any: () => boolean;
  /** Replaces all marks: a new scan replaces the marks of the old one, never adds to them. */
  replace: (next: ReadonlyMap<string, Mark>) => void;
  /** Forgets the mark of one item, which the user has seen (a click). */
  seen: (key: string) => void;
  /** Forgets all marks. */
  clear: () => void;
}

/** A store of marks for one screen. */
export function createMarks(): Marks {
  const [marks, setMarks] = createSignal<ReadonlyMap<string, Mark>>(new Map());
  return {
    of: (key) => marks().get(key),
    keys: () => [...marks().keys()],
    any: () => marks().size > 0,
    replace: (next) => setMarks(new Map(next)),
    seen: (key) =>
      setMarks((previous) => {
        if (!previous.has(key)) {
          return previous;
        }
        const next = new Map(previous);
        next.delete(key);
        return next;
      }),
    clear: () => setMarks(new Map()),
  };
}
