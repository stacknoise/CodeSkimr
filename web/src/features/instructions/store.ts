import { createSignal } from "solid-js";
import { ApiError } from "../../shared/api/client";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { ALL, COMMAND, CONFLICT_CODE, NOT_FOUND_CODE, SAVE, SAVED, VISIBILITY } from "./consts";
import type {
  AgentWriteOut,
  Conflict,
  Draft,
  GetOut,
  Instruction,
  InstructionFilter,
  ListOut,
  WriteOut,
} from "./types";

const [rows, setRows] = createSignal<readonly Instruction[]>([]);
const [loaded, setLoaded] = createSignal(false);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [agentWrite, setAgentWrite] = createSignal<AgentWriteOut | null>(null);
const [settingFailure, setSettingFailure] = createSignal<Failure | null>(null);

/** The instructions of the last read, without their text. */
export const instructions = rows;
/** Whether the list was read at least once. */
export const instructionsLoaded = loaded;
/** The failure of the last read of the list, `null` if it worked. */
export const instructionsFailure = failure;
/** The setting "agents may write" as the server told it last; `null` before the first answer. */
export const agentWriteSetting = agentWrite;
/** The failure of the last read or change of the setting. */
export const agentWriteFailure = settingFailure;

/** The filter that lets every instruction pass. */
export const NO_FILTER: InstructionFilter = {
  scope: ALL,
  status: ALL,
  origin: ALL,
  search: "",
};

/** Reads the list of a project. A failed read keeps the rows that were shown. */
export async function loadInstructions(project: number): Promise<void> {
  try {
    const answer = await runCommand<ListOut>(COMMAND.list, { project });
    setRows(answer.instructions);
    setFailure(null);
  } catch (error) {
    setFailure(failed(error));
  } finally {
    setLoaded(true);
  }
}

/** Reads one instruction with its text. `null` if it does not exist any more.
 *
 * @throws ApiError for every other failure.
 */
export async function readInstruction(project: number, id: number): Promise<Instruction | null> {
  try {
    return (await runCommand<GetOut>(COMMAND.get, { project, id })).instruction;
  } catch (error) {
    if (error instanceof ApiError && error.code === NOT_FOUND_CODE) {
      return null;
    }
    throw error;
  }
}

/** Reads the setting "agents may write" of a project. */
export async function loadAgentWrite(project: number): Promise<void> {
  try {
    setAgentWrite(await runCommand<AgentWriteOut>(COMMAND.settings, { project }));
    setSettingFailure(null);
  } catch (error) {
    setSettingFailure(failed(error));
  }
}

/** Changes the setting; the answer is what holds now. */
export async function changeAgentWrite(project: number, value: string): Promise<void> {
  try {
    const input = { project, agent_write: value };
    setAgentWrite(await runCommand<AgentWriteOut>(COMMAND.settingsSet, input));
    setSettingFailure(null);
  } catch (error) {
    setSettingFailure(failed(error));
  }
}

/** The result of a save. */
export type SaveResult =
  | { kind: typeof SAVE.saved; instruction: Instruction }
  | { kind: typeof SAVE.conflict; conflict: Conflict }
  | { kind: typeof SAVE.failed; failure: Failure };

/** The input of `instructions.write` for a draft. A new section is for all agents, because the
 * text of a person is approved at once; an existing one keeps what it has. */
function writeInput(
  project: number,
  draft: Draft,
  base: Instruction | null,
): Record<string, unknown> {
  return {
    project,
    ...(base === null ? {} : { id: base.id, base_revision: base.revision }),
    title: draft.title,
    body: draft.text,
    scope: { kind: draft.scopeKind, name: draft.scopeName },
    visibility: base?.visibility ?? VISIBILITY.project,
    ...(draft.reason.trim() === "" ? {} : { reason: draft.reason }),
  };
}

/** The version that is stored now, to put next to the draft after a conflict. */
async function conflictOf(project: number, draft: Draft, base: Instruction): Promise<SaveResult> {
  try {
    const theirs = await readInstruction(project, base.id);
    return theirs === null
      ? { kind: SAVE.failed, failure: { code: NOT_FOUND_CODE } }
      : { kind: SAVE.conflict, conflict: { mine: draft, mineRevision: base.revision, theirs } };
  } catch (error) {
    return { kind: SAVE.failed, failure: failed(error) };
  }
}

/** Saves a draft as a new section (`base` is `null`) or over `base`. Nothing is saved when the
 * revision of `base` is not the current one: the answer then holds both versions. */
export async function saveInstruction(
  project: number,
  draft: Draft,
  base: Instruction | null,
): Promise<SaveResult> {
  try {
    const answer = await runCommand<WriteOut>(COMMAND.write, writeInput(project, draft, base));
    if (answer.result !== SAVED) {
      return { kind: SAVE.failed, failure: { code: null } };
    }
    await loadInstructions(project);
    return { kind: SAVE.saved, instruction: answer.instruction };
  } catch (error) {
    if (base !== null && error instanceof ApiError && error.code === CONFLICT_CODE) {
      return conflictOf(project, draft, base);
    }
    return { kind: SAVE.failed, failure: failed(error) };
  }
}

/** Deletes an instruction for good and reads the list again. `null` if it worked. */
export async function deleteInstruction(project: number, id: number): Promise<Failure | null> {
  try {
    await runCommand(COMMAND.remove, { project, id });
    await loadInstructions(project);
    return null;
  } catch (error) {
    return failed(error);
  }
}

/** Forgets what was read, so that a screen starts from nothing (the tests of the screen). */
export function resetInstructions(): void {
  setRows([]);
  setLoaded(false);
  setFailure(null);
  setAgentWrite(null);
  setSettingFailure(null);
}
