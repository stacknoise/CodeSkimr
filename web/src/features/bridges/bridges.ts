import { createSignal } from "solid-js";
import { ApiError } from "../../shared/api/client";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { failed, type Failure } from "../explorer/failure";
import { COMMAND, TAB, type Tab } from "./consts";
import type { BridgesInput, BridgesOut, RuleInput, SuggestOut } from "./types";

const [data, setData] = createSignal<BridgesOut | null>(null);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [suggested, setSuggested] = createSignal<SuggestOut | null>(null);
const [suggestFailure, setSuggestFailure] = createSignal<Failure | null>(null);
const [tab, setTab] = createSignal<Tab>(TAB.rules);
/** Counts the loads, so that an answer for a project that is no longer shown is dropped. */
let latest = 0;

/** What the server said about the bridge rules of the project. */
export const bridgesData = data;
/** The failure of the last read; `null` if it worked. */
export const bridgesFailure = failure;
/** The drafts found in the files of the project; `null` until they are asked for. */
export const suggestedData = suggested;
/** The failure of the last search for drafts. */
export const suggestedFailure = suggestFailure;
/** The tab that is shown. */
export const shownTab = tab;
/** Shows another tab. */
export const showTab = setTab;

/** Reads the rules of a project with their links. */
export async function loadBridges(project: number, quiet = false): Promise<void> {
  const mine = ++latest;
  if (!quiet) {
    setData(null);
  }
  setFailure(null);
  try {
    const read = await runCommand<BridgesOut>(COMMAND.show, { project });
    if (mine === latest) {
      setData(read);
    }
  } catch (error) {
    if (mine === latest && !quiet) {
      setFailure(failed(error));
    }
  }
}

/** Looks for the interface files of the project and reads the drafts of rules from them. */
export async function loadSuggestions(project: number): Promise<void> {
  const mine = latest;
  setSuggestFailure(null);
  try {
    const read = await runCommand<SuggestOut>(COMMAND.suggest, { project });
    if (mine === latest) {
      setSuggested(read);
    }
  } catch (error) {
    if (mine === latest) {
      setSuggestFailure(failed(error));
    }
  }
}

/** The input that writes `rules` into the project file, with the version that was read. */
export function inputFor(project: number, rules: RuleInput[]): BridgesInput | null {
  const read = data();
  if (read === null) {
    return null;
  }
  return {
    project,
    max_links: read.max_links,
    rules,
    ...(read.file_version === undefined ? {} : { file_version: read.file_version }),
  };
}

/** What the rules of `input` would link in the newest scan; `null` if they are not valid. */
export async function previewBridges(input: BridgesInput): Promise<BridgesOut | null> {
  try {
    return await runCommand<BridgesOut>(COMMAND.preview, input);
  } catch {
    return null;
  }
}

const [saveFailure, setSaveFailure] = createSignal<ErrorCode | null | undefined>(undefined);
/** The code of the failed save; `null` for a failure without a code, `undefined` if it did not
 * fail. */
export const saveFailed = saveFailure;

/** Forgets the failure of the last save. */
export function forgetSaveFailure(): void {
  setSaveFailure(undefined);
}

/** Writes `input` into the project file and reads the rules again. Returns whether it worked. */
export async function saveBridges(input: BridgesInput): Promise<boolean> {
  setSaveFailure(undefined);
  try {
    await runCommand(COMMAND.set, input);
  } catch (error) {
    setSaveFailure(error instanceof ApiError ? error.code : null);
    return false;
  }
  await loadBridges(input.project);
  await loadSuggestions(input.project);
  return true;
}

/** Writes `rules` as the whole set of rules of the project; `false` if they are not valid or the
 * write failed. */
export async function saveRuleList(project: number, rules: RuleInput[] | null): Promise<boolean> {
  const input = rules === null ? null : inputFor(project, rules);
  return input === null ? false : saveBridges(input);
}

/** Forgets what was read, when the screen is left. */
export function resetBridges(): void {
  latest += 1;
  setData(null);
  setFailure(null);
  setSuggested(null);
  setSuggestFailure(null);
  setSaveFailure(undefined);
  setTab(TAB.rules);
}
