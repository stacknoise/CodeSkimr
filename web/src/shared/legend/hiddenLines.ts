import { createSignal } from "solid-js";
import { HIDDEN_LINES_PREFIX, KIND_SEPARATOR, type LegendDiagram } from "./consts";

function storage(): Storage | undefined {
  try {
    return window.sessionStorage;
  } catch {
    return undefined;
  }
}

function read(key: string): ReadonlySet<string> {
  try {
    const text = storage()?.getItem(key) ?? "";
    return new Set(text.split(KIND_SEPARATOR).filter((kind) => kind !== ""));
  } catch {
    return new Set();
  }
}

function write(key: string, kinds: ReadonlySet<string>): void {
  try {
    storage()?.setItem(key, [...kinds].join(KIND_SEPARATOR));
  } catch {
    // The choice then lasts until the page is left; nothing else depends on it.
  }
}

/** The line types a diagram hides, chosen in its legend. They are kept in `sessionStorage`, so they
 * survive a move to another screen and a reload, and end with the browser window (ADR 0172). */
export interface HiddenLines {
  /** Whether the line type is hidden. */
  isHidden: (kind: string) => boolean;
  /** Hides the line type, or shows it again. */
  toggle: (kind: string) => void;
}

/** The hidden line types of one diagram; the choice is read once and written at each change. */
export function createHiddenLines(diagram: LegendDiagram): HiddenLines {
  const key = HIDDEN_LINES_PREFIX + diagram;
  const [hidden, setHidden] = createSignal<ReadonlySet<string>>(read(key));
  return {
    isHidden: (kind) => hidden().has(kind),
    toggle: (kind) => {
      const next = new Set(hidden());
      if (!next.delete(kind)) {
        next.add(kind);
      }
      write(key, next);
      setHidden(next);
    },
  };
}
