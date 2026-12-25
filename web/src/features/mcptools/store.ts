import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { COMMAND } from "./consts";
import type { McpTools } from "./types";

const [tools, setTools] = createSignal<McpTools | null>(null);
const [failure, setFailure] = createSignal<Failure | null>(null);

/** The switches of the app as the server told them last; `null` before the first answer. */
export const appTools = tools;
/** The failure of the last read or change; `null` if it worked. */
export const appToolsFailure = failure;

/** Asks a command about the switches and keeps its answer, or the failure. */
async function ask(command: string, input?: object): Promise<void> {
  try {
    setTools(await runCommand<McpTools>(command, input));
    setFailure(null);
  } catch (error) {
    setFailure(failed(error));
  }
}

/** Reads the switches of the app. */
export function loadAppTools(): Promise<void> {
  return ask(COMMAND.appGet);
}

/** Switches tools of the app on or off; the answer is what holds now. */
export function changeAppTools(names: readonly string[], on: boolean): Promise<void> {
  return ask(COMMAND.appSet, { tools: names, on });
}
