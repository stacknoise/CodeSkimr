import { ESCAPE_KEY } from "../../shared/keys/consts";
import { useKeydown } from "../../shared/keys/keydown";
import { CHIPS, KEY, NONE, STEP_DOWN, STEP_UP, type Filter } from "./consts";
import type { Entry } from "./entries";

/** Registers `Ctrl+K` (`Cmd+K` on a Mac) for the whole page, also while a field has the focus; with
 * `Shift` it runs `advanced` (the overlay) when given. */
export function useSearchShortcut(open: () => void, advanced?: () => void): void {
  useKeydown((event) => {
    if ((event.ctrlKey || event.metaKey) && !event.altKey && event.key.toLowerCase() === KEY.open) {
      event.preventDefault();
      (event.shiftKey && advanced ? advanced : open)();
    }
  });
}

/** The entry the choice moves to for an arrow key, or `NONE` for any other key. */
export function moveChoice(key: string, at: number, count: number): number {
  if (count === 0) {
    return NONE;
  }
  if (key === KEY.down) {
    return Math.min(count - 1, at + STEP_DOWN);
  }
  return key === KEY.up ? Math.max(0, at + STEP_UP) : NONE;
}

/** The chip after the current one, wrapping around; `STEP_UP` goes backwards. A chip that is not
 * usable (greyed out) is skipped. */
export function nextChip(
  current: Filter,
  step: number,
  usable: (filter: Filter) => boolean = () => true,
): Filter {
  const at = CHIPS.findIndex((chip) => chip.filter === current);
  for (let moved = 1; moved <= CHIPS.length; moved += 1) {
    const next = CHIPS[(at + step * moved + CHIPS.length * moved) % CHIPS.length]?.filter;
    if (next !== undefined && usable(next)) {
      return next;
    }
  }
  return current;
}

/** What the keys of the overlay ask for. */
export interface SearchKeyActions {
  close: () => void;
  choose: (index: number) => void;
  activate: (entry: Entry) => void;
  chip: (step: number) => void;
  copy: (entry: Entry) => boolean;
  editor: (entry: Entry) => void;
  graph: (entry: Entry) => void;
}

/** Runs `Enter` (open), `Alt+Enter` (editor) or `Ctrl+Enter` (map); whether it ran. */
function runEnter(
  event: KeyboardEvent,
  entry: Entry | undefined,
  actions: SearchKeyActions,
): boolean {
  if (event.key !== KEY.enter || !entry) {
    return false;
  }
  if (event.altKey && !event.ctrlKey) {
    actions.editor(entry);
  } else if (event.ctrlKey && !event.altKey) {
    actions.graph(entry);
  } else if (!event.ctrlKey && !event.altKey) {
    actions.activate(entry);
  } else {
    return false;
  }
  return true;
}

/** Copies the name on `Ctrl+C` when no text of the input is selected; whether it was copied. */
function runCopy(
  event: KeyboardEvent,
  entry: Entry | undefined,
  actions: SearchKeyActions,
  hasSelection: boolean,
): boolean {
  const asked = (event.ctrlKey || event.metaKey) && event.key.toLowerCase() === KEY.copy;
  return asked && !!entry && !hasSelection && actions.copy(entry);
}

/** The keys of the overlay: arrows choose, `Enter` opens, `Ctrl+Enter` shows the layer in the map, `Tab` changes the filter, `Ctrl+C`
 * copies the name when no text of the input is selected, `Esc` closes. */
export function onSearchKey(
  event: KeyboardEvent,
  entries: Entry[],
  at: number,
  actions: SearchKeyActions,
  hasSelection: boolean,
): void {
  const entry = entries[at];
  const moved = moveChoice(event.key, at, entries.length);
  if (event.key === ESCAPE_KEY) {
    actions.close();
  } else if (moved !== NONE) {
    actions.choose(moved);
  } else if (event.key === KEY.tab) {
    actions.chip(event.shiftKey ? STEP_UP : STEP_DOWN);
  } else if (!runEnter(event, entry, actions) && !runCopy(event, entry, actions, hasSelection)) {
    return;
  }
  event.preventDefault();
}
