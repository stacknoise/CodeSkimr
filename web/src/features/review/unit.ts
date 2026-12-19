import { createSignal } from "solid-js";

/** What the user chose for a module or a namespace in the preview (ADR 0257 point 3): the ids of
 * the files that are sent and how many files the confirmation named. A single symbol has none. */
export interface UnitChoice {
  files: number[];
  confirm_files: number;
}

/** What the user did on the start page of one unit: the files ticked (`null` while the default of
 * the server counts) and whether the confirmation is ticked. It belongs to one symbol. */
interface UnitState {
  symbol: number | null;
  files: readonly number[] | null;
  confirmed: boolean;
}

const NONE: UnitState = { symbol: null, files: null, confirmed: false };

const [choice, setChoice] = createSignal<UnitChoice | null>(null);
const [state, setState] = createSignal<UnitState>(NONE);
const [blocked, setBlocked] = createSignal(false);

/** The choice for a module or a namespace; `null` for a symbol with a text of its own. */
export const reviewUnitChoice = choice;
export const setReviewUnitChoice = setChoice;
/** Whether the review of the unit cannot start now (no confirmation, no file, too large). */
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

/** Remembers the ticked files of a symbol; the confirmation has to be given again. */
export function selectUnitFiles(symbol: number, files: readonly number[]): void {
  setState({ symbol, files, confirmed: false });
}

/** Remembers whether the confirmation of a symbol is ticked. */
export function confirmUnit(symbol: number, confirmed: boolean): void {
  setState({ ...unitState(symbol), confirmed });
}

/** Forgets the choice (a closed project, the unit is left). */
export function resetReviewUnit(): void {
  setChoice(null);
  setState(NONE);
  setBlocked(false);
}
