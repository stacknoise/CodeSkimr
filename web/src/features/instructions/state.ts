import { createSignal } from "solid-js";
import { failed, type Failure } from "../explorer/failure";
import { VIEW, type View } from "./consts";
import { readInstruction } from "./store";
import type { Instruction } from "./types";

const [selected, setSelected] = createSignal<number | null>(null);
const [detail, setDetail] = createSignal<Instruction | null>(null);
const [detailFailure, setDetailFailure] = createSignal<Failure | null>(null);
const [view, setView] = createSignal<View>(VIEW.read);
const [creating, setCreating] = createSignal(false);

/** The id of the instruction that is chosen in the list. */
export const selectedId = selected;
/** The chosen instruction with its text; `null` until it is read. */
export const detailOf = detail;
/** Why the chosen instruction could not be read, `null` if it could. */
export const detailError = detailFailure;
/** What the right side shows: reading, the editor or the origin. */
export const currentView = view;
/** Whether the editor writes a new section. */
export const isCreating = creating;

/** Chooses an instruction and reads it with its text. The answer of an older choice is dropped, so
 * a quick second choice never shows the text of the first. */
export async function chooseInstruction(project: number, id: number): Promise<void> {
  setSelected(id);
  setView(VIEW.read);
  setCreating(false);
  setDetailFailure(null);
  setDetail(null);
  try {
    const found = await readInstruction(project, id);
    if (selected() !== id) {
      return;
    }
    setDetail(found);
    setSelected(found === null ? null : id);
  } catch (error) {
    if (selected() === id) {
      setDetailFailure(failed(error));
    }
  }
}

/** Shows an instruction that was just saved or read, in the mode of reading. */
export function showSaved(instruction: Instruction): void {
  setSelected(instruction.id);
  setDetail(instruction);
  setDetailFailure(null);
  setCreating(false);
  setView(VIEW.read);
}

/** Opens the editor for the chosen instruction. */
export function startEditing(): void {
  setCreating(false);
  setView(VIEW.edit);
}

/** Opens the editor for a new section. */
export function startCreating(): void {
  setCreating(true);
  setView(VIEW.edit);
}

/** Shows the origin of the chosen instruction. */
export function showOrigin(): void {
  setView(VIEW.origin);
}

/** Goes back to reading the chosen instruction. */
export function backToReading(): void {
  setCreating(false);
  setView(VIEW.read);
}

/** Forgets the choice, for example after the instruction was deleted. */
export function clearChoice(): void {
  setSelected(null);
  setDetail(null);
  setDetailFailure(null);
  backToReading();
}

/** Forgets everything the screen holds (the tests of the screen). */
export function resetInstructionsView(): void {
  clearChoice();
}
