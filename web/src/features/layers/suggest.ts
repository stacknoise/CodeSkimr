import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { COMMAND } from "./consts";
import { setLayersDraft } from "./layers";
import { asEntries } from "./suggestOrder";
import type { Suggestion } from "./types";

const [open, setOpen] = createSignal(false);

/** Whether the window "Suggest layers" is shown. */
export const suggestOpen = open;

/** Shows the window. */
export function openSuggest(): void {
  setOpen(true);
}

/** Closes the window; nothing was stored. */
export function closeSuggest(): void {
  setOpen(false);
}

/** Asks for the suggestion for a project (nothing is stored on the server either). */
export function loadSuggestion(project: number): Promise<Suggestion> {
  return runCommand<Suggestion>(COMMAND.suggest, { project });
}

/** Puts the suggested layers into the editor as unsaved changes and closes the window. */
export function takeOver(found: Suggestion): void {
  setLayersDraft(asEntries(found.layers));
  closeSuggest();
}
