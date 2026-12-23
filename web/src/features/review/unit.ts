import { createSignal } from "solid-js";

/** What the user chose for a module or a namespace in the preview (ADR 0257 point 3): the ids of
 * the files that are sent. A single symbol has none. */
export interface UnitChoice {
  files: number[];
}

/** What the user did on the start page of one unit: the files ticked (`null` while the default of
 * the server counts). It belongs to one symbol. */
interface UnitState {
  symbol: number | null;
  files: readonly number[] | null;
}

const NONE: UnitState = { symbol: null, files: null };

const [choice, setChoice] = createSignal<UnitChoice | null>(null);
const [state, setState] = createSignal<UnitState>(NONE);
const [blocked, setBlocked] = createSignal(false);

/** The choice for a module or a namespace; `null` for a symbol with a text of its own. */
export const reviewUnitChoice = choice;
export const setReviewUnitChoice = setChoice;
/** Whether the review of the unit cannot start now (no file, too large). */
export const reviewUnitBlocked = blocked;
export const setReviewUnitBlocked = setBlocked;

/** What the user did for this symbol; another symbol starts from nothing. */
export function unitState(symbol: number): UnitState {
  const now = state();
  return now.symbol === symbol ? now : { ...NONE, symbol };
}

/** The ids the user ticked for this symbol, `null` while the default of the server counts. */
export function reviewUnitSelection(symbol: number): readonly number[] | null {
  return unitState(symbol).files;
}

/** Remembers the ticked files of a symbol. */
export function selectUnitFiles(symbol: number, files: readonly number[]): void {
  setState({ symbol, files });
}

/** Forgets the choice (a closed project, the unit is left). */
export function resetReviewUnit(): void {
  setChoice(null);
  setState(NONE);
  setBlocked(false);
}
