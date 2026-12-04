import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import {
  ALL,
  COMMAND,
  LINK_TAG,
  EXPORT_FILE,
  EXPORT_TYPE,
  JSON_INDENT,
  READ_LIMIT,
} from "./consts";
import type { McpCall, McpFilter, McpLogOut, McpSettings } from "./types";

const [calls, setCalls] = createSignal<readonly McpCall[]>([]);
const [loaded, setLoaded] = createSignal(false);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [settings, setSettings] = createSignal<McpSettings | null>(null);
const [settingsFailure, setSettingsFailure] = createSignal<Failure | null>(null);
const [live, setLive] = createSignal(true);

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
  tool: ALL,
  project: ALL,
  errorsOnly: false,
  search: "",
};

/** Reads the newest calls. A failed read keeps the calls that were shown. */
export async function loadMcpLog(signal?: AbortSignal): Promise<void> {
  try {
    const answer = await runCommand<McpLogOut>(COMMAND.list, { limit: READ_LIMIT }, signal);
    setCalls(answer.calls);
    setFailure(null);
  } catch (error) {
    setFailure(failed(error));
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
  change: Partial<Pick<McpSettings, "enabled" | "stdio" | "http" | "level">>,
): Promise<void> {
  try {
    setSettings(await runCommand<McpSettings>(COMMAND.settingsSet, change));
    setSettingsFailure(null);
  } catch (error) {
    setSettingsFailure(failed(error));
  }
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
  setLoaded(false);
  setFailure(null);
  setSettings(null);
  setSettingsFailure(null);
  setLive(true);
}
