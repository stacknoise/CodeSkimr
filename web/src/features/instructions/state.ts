import { createSignal } from "solid-js";
import { failed, type Failure } from "../explorer/failure";
import { PAGE, REQUEST, VIEW, type Page, type View } from "./consts";
import { readInstruction } from "./store";
import type { Instruction, Scope } from "./types";

const [selected, setSelected] = createSignal<number | null>(null);
const [detail, setDetail] = createSignal<Instruction | null>(null);
const [detailFailure, setDetailFailure] = createSignal<Failure | null>(null);
const [view, setView] = createSignal<View>(VIEW.read);
const [creating, setCreating] = createSignal(false);
const [page, setPage] = createSignal<Page>(PAGE.all);
const [editing, setEditing] = createSignal<Instruction | null>(null);
const [newScope, setNewScope] = createSignal<Scope | null>(null);
const [requestedReview, setRequestedReview] = createSignal<string | null>(null);
const [asked, setAsked] = createSignal<OpenRequest | null>(null);

/** What another screen asks the screen of the instructions to do when it opens. */
export type OpenRequest =
  | { kind: typeof REQUEST.open | typeof REQUEST.edit; id: number }
  | { kind: typeof REQUEST.create; scope: Scope }
  | { kind: typeof REQUEST.review; key?: string };

/** What a new section applies to when the editor was opened for a place; `null` for the whole
 * project. */
export const newSectionScope = newScope;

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

/** The page that is shown: all instructions or the proposals that wait. */
export const currentPage = page;
/** Shows a page of the screen. */
export const showPage = setPage;
/** What the editor starts from when it was opened for a proposal: the document with the text of
 * the proposal. `null` for the chosen document as it is. */
export const editedInstruction = editing;

/** Opens the editor on the text of a proposal: saving it approves that text as the person's own
 * (the document is replaced and the other proposals become outdated). */
export function startEditingProposal(instruction: Instruction): void {
  setCreating(false);
  setEditing(instruction);
  setView(VIEW.edit);
}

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
  setEditing(null);
  setSelected(instruction.id);
  setDetail(instruction);
  setDetailFailure(null);
  setCreating(false);
  setView(VIEW.read);
}

/** Opens the editor for the chosen instruction. */
export function startEditing(): void {
  setCreating(false);
  setEditing(null);
  setView(VIEW.edit);
}

/** Opens the editor for a new section. */
export function startCreating(): void {
  setNewScope(null);
  setCreating(true);
  setEditing(null);
  setView(VIEW.edit);
}

/** Shows one part of the popup of the chosen instruction: reading, the origin or the editor. */
export function showView(next: View): void {
  setCreating(false);
  setEditing(null);
  setView(next);
}

/** Whether the editor is the whole page: for a new section and for the text of a proposal. The
 * editor of a chosen instruction is a part of its popup. */
export function pageEditorOpen(): boolean {
  return view() === VIEW.edit && (creating() || editing() !== null);
}

/** Shows the origin of the chosen instruction. */
export function showOrigin(): void {
  setView(VIEW.origin);
}

/** Goes back to reading the chosen instruction. */
export function backToReading(): void {
  setCreating(false);
  setEditing(null);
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
  setPage(PAGE.all);
}

/** Opens the editor for a new section that applies to `scope`. */
export function startCreatingAt(scope: Scope): void {
  startCreating();
  setNewScope(scope);
}

/** Asks the screen to do something as soon as it opens (the panel of the explorer leads there). */
export function askToOpen(request: OpenRequest): void {
  setAsked(request);
}

/** Does what was asked for, once: the screen has cleared its choice and reads the project. */
export async function applyRequest(project: number): Promise<void> {
  const request = asked();
  setAsked(null);
  if (request === null) {
    return;
  }
  if (request.kind === REQUEST.create) {
    startCreatingAt(request.scope);
  } else if (request.kind === REQUEST.review) {
    setPage(PAGE.review);
    setRequestedReview(request.key ?? null);
  } else {
    await chooseInstruction(project, request.id);
    if (request.kind === REQUEST.edit && selected() === request.id) {
      startEditing();
    }
  }
}

/** The key of the proposal that another screen asked to see; the page of the proposals takes it
 * once and chooses it. */
export function takeRequestedReview(): string | null {
  const key = requestedReview();
  setRequestedReview(null);
  return key;
}

/** Whether a proposal was asked for and not chosen yet (the page of the proposals reacts to it). */
export const reviewAsked = () => requestedReview() !== null;
