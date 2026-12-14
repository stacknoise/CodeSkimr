import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { openSearchToPick } from "../search/search";
import { failed, type Failure } from "../explorer/failure";
import {
  COMMAND,
  DEFAULT_TAB,
  LOOKUP_TAB,
  SIMILAR_MODE,
  type LookupTab,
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
export const setSymbolText = setSymbol;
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
      : { project, symbol: symbol().trim() };
  return ask<SimilarAnswer>(LOOKUP_TAB.similar, project, [COMMAND.similar, input], setSimilar);
}

/** Opens the search of the symbols to choose the function that the question starts from; the full
 * name of the chosen one goes into the field, and the question runs at once. */
export function pickFunction(project: number): void {
  openSearchToPick({
    title: t(I18N_KEYS.LOOKUP_SYMBOL_PICK_TITLE),
    onPick: (hit) => {
      setSymbol(hit.qualified_name);
      void findSimilar(project);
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
