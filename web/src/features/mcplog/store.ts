import { createSignal } from "solid-js";
import { SORT_DIRECTION } from "../../shared/table/consts";
import type { SortState } from "../../shared/table/sort";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import {
  ALL,
  COMMAND,
  DEFAULT_SORT,
  LINK_TAG,
  EXPORT_FILE,
  EXPORT_TYPE,
  JSON_INDENT,
  READ_LIMIT,
  SORT_COLUMN_OF,
} from "./consts";
import type { McpAnswerOut, McpCall, McpChoices, McpFilter, McpLogOut, McpSettings } from "./types";

const [calls, setCalls] = createSignal<readonly McpCall[]>([]);
const [loaded, setLoaded] = createSignal(false);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [settings, setSettings] = createSignal<McpSettings | null>(null);
const [settingsFailure, setSettingsFailure] = createSignal<Failure | null>(null);
const [live, setLive] = createSignal(true);
const [matching, setMatching] = createSignal(0);
const [choices, setChoices] = createSignal<McpChoices>({ clients: [], tools: [], projects: [] });

/** The calls of the last read, the newest first. */
export const mcpCalls = calls;
/** Whether the log was read at least once. */
export const mcpLoaded = loaded;
/** The failure of the last read, `null` if it worked. */
export const mcpFailure = failure;
/** The switch and the level as the server told them last; `null` before the first answer. */
export const mcpSettings = settings;
/** The failure of the last read or change of the settings. */
export const mcpSettingsFailure = settingsFailure;
/** Whether the screen reads the log again and again. */
export const mcpLive = live;
/** Turns the live reading on or off. */
export const setMcpLive = setLive;

/** The filter that lets every call pass. */
export const NO_FILTER: McpFilter = {
  client: ALL,
  version: ALL,
  tool: ALL,
  project: ALL,
  errorsOnly: false,
  search: "",
};

const [filter, setFilter] = createSignal<McpFilter>(NO_FILTER);
const [sort, setSort] = createSignal<SortState | null>(DEFAULT_SORT);

/** What the filter above the table asks for; the server filters before it cuts (ADR 0205). */
export const mcpFilter = filter;
export const setMcpFilter = setFilter;
/** How the table is sorted; the server sorts before it cuts (ADR 0205). */
export const mcpSort = sort;
export const setMcpSort = setSort;
/** How many calls match the filter, before the cut at the limit. */
export const mcpMatching = matching;
/** The values the dropdowns of the filter offer: those of the whole log. */
export const mcpChoices = choices;

/** The input of a read: the filter and the sort as the server takes them. */
function listInput(): Record<string, unknown> {
  const asked = filter();
  const order = sort();
  return {
    limit: READ_LIMIT,
    ...(asked.client === ALL ? {} : { client: asked.client }),
    ...(asked.version === ALL ? {} : { client_version: asked.version }),
    ...(asked.tool === ALL ? {} : { tool: asked.tool }),
    ...(asked.project === ALL ? {} : { project: Number(asked.project) }),
    ...(asked.errorsOnly ? { errors_only: true } : {}),
    ...(asked.search.trim() === "" ? {} : { search: asked.search.trim() }),
    ...(order === null
      ? {}
      : {
          sort: {
            column: SORT_COLUMN_OF[order.column] ?? order.column,
            descending: order.direction === SORT_DIRECTION.descending,
          },
        }),
  };
}

/** The number of the newest read; an older answer that comes late is dropped. */
let latestRead = 0;

/** Reads the calls that match the filter, in the order of the sort. A failed read keeps the calls
 * that were shown. */
export async function loadMcpLog(signal?: AbortSignal): Promise<void> {
  const mine = ++latestRead;
  try {
    const answer = await runCommand<McpLogOut>(COMMAND.list, listInput(), signal);
    if (mine === latestRead) {
      setCalls(answer.calls);
      setMatching(answer.matching);
      setChoices({ clients: answer.clients, tools: answer.tools, projects: answer.projects });
      setFailure(null);
    }
  } catch (error) {
    if (mine === latestRead) {
      setFailure(failed(error));
    }
  } finally {
    setLoaded(true);
  }
}

/** Reads the switch and the level. */
export async function loadMcpSettings(): Promise<void> {
  try {
    setSettings(await runCommand<McpSettings>(COMMAND.settings));
    setSettingsFailure(null);
  } catch (error) {
    setSettingsFailure(failed(error));
  }
}

/** Changes what is given of the switch and the level; the answer is what holds now. */
export async function changeMcpSettings(
  change: Partial<Pick<McpSettings, "enabled" | "stdio" | "http" | "level" | "answers">>,
): Promise<void> {
  try {
    setSettings(await runCommand<McpSettings>(COMMAND.settingsSet, change));
    setSettingsFailure(null);
  } catch (error) {
    setSettingsFailure(failed(error));
  }
}

/** The stored answer of one call (ADR 0273); the text is `null` if the call has none. */
export function loadMcpAnswer(id: number): Promise<McpAnswerOut> {
  return runCommand<McpAnswerOut>(COMMAND.answer, { id });
}

/** Deletes every recorded call and reads the log again. */
export async function clearMcpLog(): Promise<void> {
  try {
    await runCommand(COMMAND.clear);
    await loadMcpLog();
    await loadMcpSettings();
  } catch (error) {
    setFailure(failed(error));
  }
}

/** Saves `shown` as a JSON file of the browser. */
export function exportMcpCalls(shown: readonly McpCall[]): void {
  const text = JSON.stringify({ calls: shown }, null, JSON_INDENT);
  const url = URL.createObjectURL(new Blob([text], { type: EXPORT_TYPE }));
  const link = document.createElement(LINK_TAG);
  link.href = url;
  link.download = EXPORT_FILE;
  link.click();
  URL.revokeObjectURL(url);
}

/** Forgets what was read, so that a screen starts from nothing (the tests of the screen). */
// codeskimr: allow CHK-102 lists the signals of the store to clear, as the reset of another store does
export function resetMcpLog(): void {
  setCalls([]);
  setMatching(0);
  setChoices({ clients: [], tools: [], projects: [] });
  setFilter(NO_FILTER);
  setSort(DEFAULT_SORT);
  setLoaded(false);
  setFailure(null);
  setSettings(null);
  setSettingsFailure(null);
  setLive(true);
}
