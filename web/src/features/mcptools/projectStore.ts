import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { COMMAND } from "./consts";
import type { ProjectMcpTools } from "./types";

const [tools, setTools] = createSignal<ProjectMcpTools | null>(null);
const [failure, setFailure] = createSignal<Failure | null>(null);

/** The switches of the project that was asked last; `null` before the first answer. */
export const projectTools = tools;
/** The failure of the last read or change; `null` if it worked. */
export const projectToolsFailure = failure;

/** Asks a command about one project and keeps its answer, or the failure. */
async function ask(command: string, project: number, more: object = {}): Promise<void> {
  try {
    setTools(await runCommand<ProjectMcpTools>(command, { project, ...more }));
    setFailure(null);
  } catch (error) {
    setFailure(failed(error));
  }
}

/** Forgets the answer, so that the page of another project does not show it. */
export function clearProjectTools(): void {
  setTools(null);
  setFailure(null);
}

/** Reads the switches of a project. */
export function loadProjectTools(project: number): Promise<void> {
  return ask(COMMAND.projectGet, project);
}

/** Switches tools of a project on or off; the answer is what holds now. */
export function changeProjectTools(
  project: number,
  names: readonly string[],
  on: boolean,
): Promise<void> {
  return ask(COMMAND.projectSet, project, { tools: names, on });
}

/** Lets a project follow the app again. */
export function resetProjectTools(project: number): Promise<void> {
  return ask(COMMAND.projectReset, project);
}
