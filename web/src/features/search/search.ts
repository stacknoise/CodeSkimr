import { createSignal } from "solid-js";
import { navigate } from "../../app/router";
import { EXPLORER_ROUTE } from "../../app/consts";
import { runCommand } from "../../shared/api/commands";
import { currentLanguage } from "../../shared/i18n/i18n";
import { activeProject, openProject } from "../../shared/project/active";
import { TYPE_KINDS } from "../explorer/consts";
import { AI_COMMAND } from "../explain/consts";
import { requestFocus } from "../../shared/navigation/navigation";
import {
  CANDIDATES_SHOWN,
  CONSTANT_KIND,
  FILTER,
  MS_DIGITS,
  SEARCH_COMMAND,
  type Filter,
} from "./consts";
import { parseQuery } from "./parse";
import { resetPreview } from "./previewState";
import type { AnswerHit, AnswerTarget, FileHit, Hit, SearchResult } from "./types";

const [open, setOpen] = createSignal(false);
const [raw, setRaw] = createSignal("");
const [chip, setChip] = createSignal<Filter>(FILTER.all);
const [hits, setHits] = createSignal<Hit[]>([]);
const [foundFiles, setFoundFiles] = createSignal<FileHit[]>([]);
const [foundAnswers, setFoundAnswers] = createSignal<AnswerHit[]>([]);
const [allowed, setAllowed] = createSignal(false);
const [scanned, setScanned] = createSignal(true);
const [failed, setFailed] = createSignal(false);
const [took, setTook] = createSignal<number | null>(null);
const [entries, setEntries] = createSignal<number | null>(null);
const [selected, setSelected] = createSignal(0);
const [suggest, setSuggest] = createSignal(false);
let focusField: (() => void) | null = null;

/** A search that picks a symbol for a caller instead of opening it in the explorer, as the
 * comparison of two symbols needs it for the second one (ADR 0154). */
export interface PickRequest {
  /** The title of the dialog. */
  title: string;
  /** Called with the symbol that was chosen, after the dialog was closed. */
  onPick: (hit: Hit) => void;
  /** If set, only these symbols can be chosen: the typed text filters this list on the client
   * and the search of the server is not asked (the call path, ADR 0217). */
  candidates?: Hit[] | undefined;
}

const [pick, setPick] = createSignal<PickRequest | null>(null);

/** What the open search is asked for, `null` for an ordinary search. */
export const searchPick = pick;

/** Counts the searches started; the answer of an earlier one is dropped. */
let sequence = 0;

/** Whether the overlay is shown. */
export const searchOpen = open;
/** What the input holds, with its prefix. */
export const searchText = raw;
/** The chip that is on. A prefix in the input wins over it. */
export const searchChip = chip;
/** How many symbols the index holds, known after the first search of the project. */
export const searchEntries = entries;
/** The symbols found. */
export const searchHits = hits;
/** The files found, best first. */
export const searchFiles = foundFiles;
/** The kept AI explanations found, only for the filter "Explanations". */
export const searchAnswers = foundAnswers;
/** Whether the filter can be used: the explanations can be searched only by a caller that holds
 * the right to use the AI explanation, which the status of it shows (ADR 0212). */
export function filterUsable(filter: Filter): boolean {
  return filter !== FILTER.explanations || allowed();
}

/** Asks whether the caller holds the right to use the AI explanation: its status is refused
 * without it. Any failure counts as no right, the filter is then greyed out. */
async function askRight(): Promise<void> {
  try {
    await runCommand(AI_COMMAND.status);
    setAllowed(true);
  } catch {
    setAllowed(false);
  }
}
/** Whether the project has a scan to search. */
export const searchScanned = scanned;
/** Whether the last search failed. */
export const searchFailed = failed;
/** How long the last search took, in milliseconds. */
export const searchMs = took;
/** Whether the list under the search field of the top bar is shown. */
export const searchSuggestOpen = suggest;
export const setSearchSuggest = setSuggest;
/** The index of the chosen entry. */
export const chosen = selected;
export const choose = setSelected;

/** Shows the overlay with an empty input. */
export function openSearch(): void {
  if (open()) {
    return;
  }
  sequence += 1;
  setRaw("");
  setChip(FILTER.all);
  setHits([]);
  setFoundFiles([]);
  setFoundAnswers([]);
  setTook(null);
  setEntries(null);
  setFailed(false);
  setSelected(0);
  setOpen(true);
  void askRight();
}

/** Tells the search which function puts the cursor into the field of the top bar; `null` when
 * the field is not shown. */
export function registerSearchField(focus: (() => void) | null): void {
  focusField = focus;
}

/** `Ctrl+K`: puts the cursor into the field of the top bar, or opens the overlay when the page has
 * no such field. */
export function focusSearch(): void {
  if (focusField === null) {
    openSearch();
  } else {
    focusField();
  }
}

/** Opens the advanced search: the overlay with the text of the field of the top bar. */
export function openAdvancedSearch(): void {
  const text = raw();
  setSuggest(false);
  openSearch();
  setRaw(text);
  void runSearch();
}

/** Shows the overlay to pick one symbol of the open project for `request`. */
export function openSearchToPick(request: PickRequest): void {
  openSearch();
  setPick(request);
  if (request.candidates !== undefined) {
    void runSearch();
  }
}

/** Closes the overlay and hands the symbol to the caller that asked for one. */
export function pickHit(hit: Hit): void {
  const request = pick();
  closeSearch();
  request?.onPick(hit);
}

/** Hides the overlay. */
export function closeSearch(): void {
  sequence += 1;
  setPick(null);
  setSuggest(false);
  resetPreview();
  setOpen(false);
}

/** Forgets what the last search found. */
function clearFound(): void {
  setHits([]);
  setFoundFiles([]);
  setFoundAnswers([]);
}

/** The symbols of `list` whose qualified name holds `text`, the nearest ones first as listed. */
function narrow(list: Hit[], text: string): Hit[] {
  const needle = text.trim().toLowerCase();
  return list
    .filter((hit) => hit.qualified_name.toLowerCase().includes(needle))
    .slice(0, CANDIDATES_SHOWN);
}

/** Lists the candidates of the search that picks from a list that the input matches, without
 * asking the server. */
function showCandidates(): void {
  sequence += 1;
  setSelected(0);
  setScanned(true);
  setFailed(false);
  setHits(narrow(pick()?.candidates ?? [], raw()));
}

/** The input of the search command for a project, a text and a filter. */
function searchInput(project: number, query: string, filter: Filter) {
  return {
    project,
    query,
    all_projects: filter === FILTER.projects,
    explanations: filter === FILTER.explanations,
    kind: filter === FILTER.constants ? CONSTANT_KIND : undefined,
    explanation_language: currentLanguage(),
  };
}

/** Searches for what the input holds. Only a text without the `>` prefix goes to the server. */
export async function runSearch(): Promise<void> {
  if (pick()?.candidates !== undefined) {
    return showCandidates();
  }
  const { filter, text } = parseQuery(raw(), chip());
  const project = activeProject();
  sequence += 1;
  const mine = sequence;
  setSelected(0);
  if (project === null || text === "" || filter === FILTER.commands) {
    clearFound();
    setTook(null);
    return;
  }
  const started = performance.now();
  try {
    const found = await runCommand<SearchResult>(
      SEARCH_COMMAND,
      searchInput(project, text, filter),
    );
    if (mine === sequence) {
      setHits(found.hits);
      setFoundFiles(found.files);
      setFoundAnswers(found.explanations ?? []);
      setScanned(found.snapshot !== null);
      setEntries(found.entries ?? null);
      setFailed(false);
      setTook(Number((performance.now() - started).toFixed(MS_DIGITS)));
    }
  } catch {
    if (mine === sequence) {
      clearFound();
      setTook(null);
      setFailed(true);
    }
  }
}

/** Sets the text of the input and searches. */
export function typeSearch(value: string): void {
  setRaw(value);
  void runSearch();
}

/** Sets the text of the field of the top bar: every filter is off, a prefix chooses one. */
export function typeInField(value: string): void {
  setChip(FILTER.all);
  typeSearch(value);
}

/** Turns a chip on and searches again. */
export function pickChip(filter: Filter): void {
  setChip(filter);
  void runSearch();
}

/** Makes the project of a hit the open one, as a hit of another project (`@`) needs. */
function showInProject(project: number): void {
  if (project !== activeProject()) {
    openProject(project);
  }
}

/** Shows a file in the explorer: its first type. */
export function openFile(file: FileHit): void {
  showInProject(file.project);
  requestFocus({ type: file.first_type, member: null, kind: null });
  closeSearch();
  navigate(EXPLORER_ROUTE.path);
}

/** Shows a hit in the explorer: the type, or the type that holds the member. External navigation
 * opens the rows down to it (blueprint 15.4). */
export function openHit(hit: Hit): void {
  openSymbol(hit.project, { id: hit.id, parent: hit.parent, kind: hit.kind });
}

/** Shows the symbol of a kept explanation in the explorer, outdated or not; nothing happens if the
 * snapshot does not hold the symbol any more. */
export function openAnswer(answer: AnswerHit): void {
  if (answer.target !== null) {
    openSymbol(answer.project, answer.target);
  }
}

function openSymbol(project: number, symbol: AnswerTarget): void {
  const isType = TYPE_KINDS.includes(symbol.kind);
  const owner = isType ? symbol.id : (symbol.parent ?? symbol.id);
  const member = owner === symbol.id ? null : symbol.id;
  showInProject(project);
  requestFocus({ type: owner, member, kind: member === null ? null : symbol.kind });
  closeSearch();
  navigate(EXPLORER_ROUTE.path);
}
