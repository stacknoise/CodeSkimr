import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { openSearchToPick } from "../search/search";
import type { Hit } from "../search/types";
import { clearSuggestions, suggestedFunctions, suggestFunctions } from "./symbolSuggest";
import { failed, type Failure } from "../explorer/failure";
import {
  COMMAND,
  DEFAULT_TAB,
  LOOKUP_TAB,
  SIMILAR_MODE,
  type LookupTab,
  UNKNOWN_SYMBOL,
  type SimilarMode,
} from "./consts";
import type { ConstantsAnswer, SimilarAnswer } from "./types";

/** What one question left: its answer or its failure. */
export interface Outcome<Answer> {
  answer: Answer | null;
  failure: Failure | null;
  /** The project the question was asked about: an answer of another project is not shown. */
  project: number;
}

/** The module keeps what the user typed and what was found, so a visit to another tab or screen
 * does not lose it. Nothing is stored: a reload forgets it. */
const [tab, setTab] = createSignal<LookupTab>(DEFAULT_TAB);
const [query, setQuery] = createSignal("");
const [mode, setMode] = createSignal<SimilarMode>(SIMILAR_MODE.snippet);
const [snippet, setSnippet] = createSignal("");
const [symbol, setSymbol] = createSignal("");
const [picked, setPicked] = createSignal<{ label: string; qualified: string } | null>(null);
const [choosing, setChoosing] = createSignal(false);
const [language, setLanguage] = createSignal("");
const [constants, setConstants] = createSignal<Outcome<ConstantsAnswer> | null>(null);
const [similar, setSimilar] = createSignal<Outcome<SimilarAnswer> | null>(null);
const [running, setRunning] = createSignal<LookupTab | null>(null);

export const lookupTab = tab;
export const showLookupTab = setTab;
export const constantsQuery = query;
export const setConstantsQuery = setQuery;
export const similarMode = mode;
export const setSimilarMode = setMode;
export const snippetText = snippet;
export const setSnippetText = setSnippet;
export const symbolText = symbol;
/** Typing changes the text; a function that was chosen before no longer stands for it. */
export const setSymbolText = (text: string): void => {
  setSymbol(text);
  setChoosing(false);
};
/** `true` while the typed name fits several functions and the user has to choose one. */
export const choosingFunction = choosing;
export const snippetLanguage = language;
export const setSnippetLanguage = setLanguage;
export const constantsOutcome = constants;
export const similarOutcome = similar;
/** The tab whose question runs now, `null` if none does. */
export const runningTab = running;

/** Asks one question and keeps what comes back. */
async function ask<Answer>(
  which: LookupTab,
  project: number,
  [command, input]: [string, Record<string, unknown>],
  keep: (outcome: Outcome<Answer>) => void,
): Promise<void> {
  setRunning(which);
  try {
    keep({ answer: await runCommand<Answer>(command, input), failure: null, project });
  } catch (error) {
    keep({ answer: null, failure: failed(error), project });
  } finally {
    setRunning(null);
  }
}

/** Finds the constants and keys whose name contains the query. */
export function findConstants(project: number): Promise<void> {
  return ask<ConstantsAnswer>(
    LOOKUP_TAB.constants,
    project,
    [COMMAND.constants, { project, query: query().trim() }],
    setConstants,
  );
}

/** Finds the functions that resemble the code or the function that was typed. */
export function findSimilar(project: number): Promise<void> {
  const input =
    mode() === SIMILAR_MODE.snippet
      ? { project, snippet: snippet(), language: language() }
      : { project, symbol: symbolName() };
  return ask<SimilarAnswer>(LOOKUP_TAB.similar, project, [COMMAND.similar, input], setSimilar).then(
    () => resolveByName(project),
  );
}

/** What names the function in the question: the full name of the function that was chosen, as long
 * as the field still shows it, else the text of the field. */
function symbolName(): string {
  const chosen = picked();
  const text = symbol().trim();
  return chosen !== null && chosen.label === text ? chosen.qualified : text;
}

/** Puts a function into the field with its short name; the question uses its full name. */
export function takeFunction(hit: Hit, project: number): void {
  setSymbol(hit.name);
  setPicked({ label: hit.name, qualified: hit.qualified_name });
  setChoosing(false);
  clearSuggestions();
  void findSimilar(project);
}

/** A part of a name is no function: the functions that hold it are looked up. One is taken at once,
 * several are listed for the user to choose from. */
async function resolveByName(project: number): Promise<void> {
  const shown = similar();
  const unknown = mode() === SIMILAR_MODE.symbol && shown?.failure?.code === UNKNOWN_SYMBOL;
  // A function that was chosen has its full name already: asking again would only loop.
  const chosen = picked();
  if (!unknown || shown?.project !== project || chosen?.label === symbol().trim()) return;
  await suggestFunctions(symbol());
  const hits = suggestedFunctions();
  const only = hits.length === 1 ? hits[0] : undefined;
  if (only !== undefined) {
    takeFunction(only, project);
  } else if (hits.length > 1) {
    setSimilar(null);
    setChoosing(true);
  }
}

/** Opens the search of the symbols to choose the function that the question starts from; the full
 * name of the chosen one goes into the field, and the question runs at once. */
export function pickFunction(project: number): void {
  openSearchToPick({
    title: t(I18N_KEYS.LOOKUP_SYMBOL_PICK_TITLE),
    onPick: (hit) => {
      takeFunction(hit, project);
    },
  });
}

/** Forgets what was typed and found. */
export function resetLookup(): void {
  setTab(DEFAULT_TAB);
  setQuery("");
  setMode(SIMILAR_MODE.snippet);
  setSnippet("");
  setSymbol("");
  setPicked(null);
  setChoosing(false);
  setLanguage("");
  setConstants(null);
  setSimilar(null);
  setRunning(null);
}

/** The outcome of a question if it was asked about `project`; an answer about another project is
 * not shown. */
export function outcomeFor<Answer>(
  outcome: Outcome<Answer> | null,
  project: number,
): Outcome<Answer> | null {
  return outcome !== null && outcome.project === project ? outcome : null;
}
