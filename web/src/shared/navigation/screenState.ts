import { SCROLL_KEY_ATTRIBUTE, SCROLL_KEY_SELECTOR, SCROLL_RESTORE_FRAMES } from "./consts";
import { QUERY_START } from "./consts";

/** What a screen leaves in the entry of the history: for which project and which newest snapshot
 * it was written, and the view state itself. */
export interface ViewMemory<T> {
  project: number;
  generation: number;
  data: T;
}

/** The scroll positions by the key of the box. */
export type Scrolls = Record<string, number>;

interface EntryState {
  views?: Record<string, ViewMemory<unknown>>;
}

function entryState(): EntryState {
  const state: unknown = window.history.state;
  return typeof state === "object" && state !== null ? (state as EntryState) : {};
}

/** Replaces the entry of the history. A browser may refuse (a `SecurityError`, the limit of calls
 * of Safari): the screen then works as before and does not remember. */
function tryReplace(state: unknown, address?: string): void {
  try {
    window.history.replaceState(state, document.title, address);
  } catch {
    // Nothing to do: the state is a convenience.
  }
}

/** The query of the address. */
export function readQuery(): URLSearchParams {
  return new URLSearchParams(window.location.search);
}

/** The address that the current one gets when parts of its query change; a value of `null` or an
 * empty text removes the part, so the address of the defaults stays short. */
function addressWith(parts: Record<string, string | null>): string {
  const query = readQuery();
  for (const [name, value] of Object.entries(parts)) {
    if (value === null || value === "") {
      query.delete(name);
    } else {
      query.set(name, value);
    }
  }
  const text = query.toString();
  return window.location.pathname + (text === "" ? "" : QUERY_START + text) + window.location.hash;
}

/** The address that the current one gets when parts of its query change, as a link target: for
 * a link that can be opened in a new tab or copied. */
export function hrefWith(parts: Record<string, string | null>): string {
  return addressWith(parts);
}

/** Changes parts of the query of the address without a new entry of the history. */
export function writeQuery(parts: Record<string, string | null>): void {
  tryReplace(window.history.state, addressWith(parts));
}

/** Like `writeQuery`, but as a new entry of the history, so that the back button returns to the
 * earlier choice (a change of the view of a screen, ADR 0157). */
export function pushQuery(parts: Record<string, string | null>): void {
  try {
    window.history.pushState(null, document.title, addressWith(parts));
  } catch {
    // The choice then does not enter the history; the screen works as before.
  }
}

/** Keeps the view state of a screen in the current entry of the history. */
export function writeView<T>(screen: string, memory: ViewMemory<T>): void {
  const state = entryState();
  tryReplace({ ...state, views: { ...state.views, [screen]: memory } });
}

/** What the entry holds for a screen, whatever project and snapshot it was written for. */
export function peekView<T>(screen: string): ViewMemory<T> | null {
  return (entryState().views?.[screen] as ViewMemory<T> | undefined) ?? null;
}

/** The view state of `memory` when it was written for this project and this newest snapshot, else
 * `null`: after a scan the rows it names may be gone (ADR 0157). */
export function viewIfCurrent<T>(
  memory: ViewMemory<T> | null,
  project: number,
  generation: number,
): T | null {
  const fits = memory?.project === project && memory.generation === generation;
  return fits ? memory.data : null;
}

/** The boxes under `root`, and `root` itself, that carry a scroll key. */
function scrollBoxes(root: HTMLElement): HTMLElement[] {
  const inside = Array.from(root.querySelectorAll<HTMLElement>(SCROLL_KEY_SELECTOR));
  return root.hasAttribute(SCROLL_KEY_ATTRIBUTE) ? [root, ...inside] : inside;
}

/** The scroll positions of the boxes in `root` (and of `root`) that carry a scroll key; with
 * `only` just the boxes with those keys. */
export function readScrolls(root: HTMLElement, only?: readonly string[]): Scrolls {
  const boxes = scrollBoxes(root).map(
    (box) => [box.getAttribute(SCROLL_KEY_ATTRIBUTE) ?? "", box] as const,
  );
  return Object.fromEntries(
    boxes
      .filter(([key]) => only === undefined || only.includes(key))
      .map(([key, box]) => [key, box.scrollTop]),
  );
}

/** Sets the scroll positions once the boxes are there and tall enough; it tries for some frames
 * because the rows appear after the answer was read. Returns a function that stops the tries. */
export function restoreScrolls(root: HTMLElement, wanted: Scrolls): () => void {
  let frames = 0;
  let handle = 0;
  const step = () => {
    const open = Object.entries(wanted).filter(([key, top]) => {
      const box = scrollBoxes(root).find((each) => each.getAttribute(SCROLL_KEY_ATTRIBUTE) === key);
      if (box === undefined || box.scrollHeight - box.clientHeight < top) {
        return top > 0;
      }
      box.scrollTop = top;
      return false;
    });
    frames += 1;
    if (open.length > 0 && frames < SCROLL_RESTORE_FRAMES) {
      handle = window.requestAnimationFrame(step);
    }
  };
  handle = window.requestAnimationFrame(step);
  return () => window.cancelAnimationFrame(handle);
}
