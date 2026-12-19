import { createSignal } from "solid-js";

/** What the user chose for a module or a namespace in the preview (ADR 0257 point 3): the ids of
 * the files that are sent and how many files the confirmation named. A single symbol has none. */
export interface UnitChoice {
  files: number[];
  confirm_files: number;
}

const [choice, setChoice] = createSignal<UnitChoice | null>(null);

/** The choice for a module or a namespace; `null` for a symbol with a text of its own. */
export const reviewUnitChoice = choice;
export const setReviewUnitChoice = setChoice;
