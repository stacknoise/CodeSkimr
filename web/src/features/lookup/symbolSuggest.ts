import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { activeProject } from "../../shared/project/active";
import { TYPE_KINDS } from "../explorer/consts";
import { SEARCH_COMMAND } from "../search/consts";
import type { Hit, SearchResult } from "../search/types";
import { SYMBOL_SUGGEST_LIMIT } from "./consts";

const [hits, setHits] = createSignal<Hit[]>([]);
const [chosen, setChosen] = createSignal(0);

/** The functions that the typed text names, as the search of the top bar finds them. */
export const suggestedFunctions = hits;
/** The index of the suggestion that `Enter` takes. */
export const chosenSuggestion = chosen;
export const chooseSuggestion = setChosen;

/** Counts the questions asked; the answer of an earlier one is dropped. */
let sequence = 0;

/** Forgets the suggestions. */
export function clearSuggestions(): void {
  sequence += 1;
  setHits([]);
  setChosen(0);
}

/** Asks the search for the symbols whose name holds `text` and keeps the functions among them:
 * a short name is enough, the full name comes with the chosen one. */
export async function suggestFunctions(text: string): Promise<void> {
  const project = activeProject();
  const query = text.trim();
  if (project === null || query === "") {
    return clearSuggestions();
  }
  sequence += 1;
  const mine = sequence;
  try {
    const found = await runCommand<SearchResult>(SEARCH_COMMAND, {
      project,
      query,
      all_projects: false,
      explanations: false,
    });
    if (mine === sequence) {
      setChosen(0);
      setHits(
        found.hits.filter((hit) => !TYPE_KINDS.includes(hit.kind)).slice(0, SYMBOL_SUGGEST_LIMIT),
      );
    }
  } catch {
    if (mine === sequence) {
      clearSuggestions();
    }
  }
}
