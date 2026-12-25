import { createSignal } from "solid-js";
import { COMMITS_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import type { SymbolPlace } from "./symbolCommits";

/** The symbol whose commits the screen "All commits" lists: where its lines are and what it is
 * called. */
export interface ChosenSymbol {
  place: SymbolPlace;
  name: string;
}

const [chosen, choose] = createSignal<ChosenSymbol | null>(null);
/** The symbol of the screen "All commits", `null` while none is chosen. */
export const chosenSymbol = chosen;

/** Chooses the symbol and opens the screen that lists all its commits. */
export function showAllCommits(symbol: ChosenSymbol): void {
  choose(symbol);
  navigate(COMMITS_ROUTE.path);
}

/** Forgets the chosen symbol (for the tests). */
export function forgetSymbol(): void {
  choose(null);
}
