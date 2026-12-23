import { createSignal } from "solid-js";
import { ApiError } from "../../shared/api/client";
import { runCommand } from "../../shared/api/commands";
import { DECISION } from "../alerts/consts";
import { recordDecision } from "../alerts/decided";
import { refreshWaiting } from "../alerts/waiting";
import { failed, type Failure } from "../explorer/failure";
import {
  ALL,
  COMMAND,
  CONFLICT_CODE,
  NOT_FOUND_CODE,
  REVIEW_COMMAND,
  SAVE,
  SAVED,
  STATUS,
  TRANSFER_COMMAND,
  VISIBILITY,
} from "./consts";
import type {
  AgentWriteOut,
  Conflict,
  Draft,
  ExportOut,
  FilesOut,
  GetOut,
  Instruction,
  InstructionFilter,
  LimitsOut,
  ListOut,
  Review,
  WriteOut,
} from "./types";

const [rows, setRows] = createSignal<readonly Instruction[]>([]);
const [loaded, setLoaded] = createSignal(false);
const [failure, setFailure] = createSignal<Failure | null>(null);
const [agentWrite, setAgentWrite] = createSignal<AgentWriteOut | null>(null);
const [settingFailure, setSettingFailure] = createSignal<Failure | null>(null);

const [limits, setLimits] = createSignal<LimitsOut | null>(null);

/** The limits of the server as it told them (issue 1146); `null` until it answered, and then the
 * screen shows no limit. */
export const instructionLimits = limits;

/** Reads the limits of the server. They do not change while it runs, so a failed read only leaves
 * the limits out of the page. */
export async function loadLimits(): Promise<void> {
  try {
    setLimits(await runCommand<LimitsOut>(COMMAND.limits, {}));
  } catch {
    setLimits(null);
  }
}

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
    await Promise.all([loadInstructions(project), loadReviews(project)]);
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
  setLimits(null);
  resetReviews();
}

const [reviews, setReviews] = createSignal<readonly Review[]>([]);
const [reviewsLoaded, setReviewsLoaded] = createSignal(false);
const [reviewsFailure, setReviewsFailure] = createSignal<Failure | null>(null);

/** What waits for a person to decide, as of the last read. */
export const openReviews = reviews;
/** Whether the proposals were read at least once. */
export const reviewsAreLoaded = reviewsLoaded;
/** The failure of the last read of the proposals, `null` if it worked. */
export const reviewsError = reviewsFailure;

/** The things to decide on in one document: its proposals, or the document itself if it is one. */
function reviewsOf(one: Instruction, proposals: GetOut["proposals"]): Review[] {
  if (one.status === STATUS.proposed) {
    return [
      {
        key: `${one.id}`,
        instruction: one,
        proposal: null,
        title: one.title,
        text: one.text ?? "",
        reason: one.reason ?? null,
        author: one.author_name,
        created: one.updated,
        revision: one.revision,
        approved: "",
        outdated: false,
      },
    ];
  }
  return proposals.map((proposal) => ({
    key: `${one.id}-${proposal.id}`,
    instruction: one,
    proposal,
    title: proposal.title,
    text: proposal.text,
    reason: proposal.reason ?? null,
    author: proposal.author_name,
    created: proposal.created,
    revision: proposal.revision,
    approved: one.text ?? "",
    outdated: proposal.base_revision !== one.revision,
  }));
}

/** Whether a proposal is the same as it was read before: nothing the person sees has changed. */
function sameReview(left: Review, right: Review): boolean {
  return (
    left.key === right.key &&
    left.revision === right.revision &&
    left.title === right.title &&
    left.text === right.text &&
    left.reason === right.reason &&
    left.approved === right.approved &&
    left.outdated === right.outdated
  );
}

/** The new list, but with the old object for each proposal that did not change, and the old list
 * itself when nothing changed: the screens that show a proposal keep their state (the tick "text
 * read", the scroll position, the focus) when the bell reads the list again. */
function keepUnchanged(before: readonly Review[], next: Review[]): readonly Review[] {
  const kept = next.map((review) => before.find((old) => sameReview(old, review)) ?? review);
  const same =
    kept.length === before.length && kept.every((review, index) => review === before[index]);
  return same ? before : kept;
}

/** Reads every proposal that waits: each document that has one is read with its text. A failed
 * read keeps what was shown. */
export async function loadReviews(project: number): Promise<void> {
  try {
    const listed = await runCommand<ListOut>(COMMAND.list, { project });
    const waiting = listed.instructions.filter(
      (one) => one.proposals > 0 || one.status === STATUS.proposed,
    );
    const read = await Promise.all(
      waiting.map((one) => runCommand<GetOut>(COMMAND.get, { project, id: one.id })),
    );
    const next = read.flatMap((answer) => reviewsOf(answer.instruction, answer.proposals));
    setReviews((before) => keepUnchanged(before, next));
    setReviewsFailure(null);
  } catch (error) {
    setReviewsFailure(failed(error));
  } finally {
    setReviewsLoaded(true);
  }
}

/** The command of a decision for a review, with the revision the person saw. */
function decisionInput(project: number, review: Review): Record<string, unknown> {
  return {
    project,
    id: review.instruction.id,
    revision: review.revision,
    ...(review.proposal === null ? {} : { proposal: review.proposal.id }),
  };
}

/** The result of a decision: `null` if it was made, otherwise why it was not. */
async function decide(command: string, project: number, review: Review): Promise<Failure | null> {
  try {
    await runCommand(command, decisionInput(project, review));
    recordDecision(
      project,
      review.title,
      command === REVIEW_COMMAND.approve ? DECISION.approved : DECISION.rejected,
    );
    return null;
  } catch (error) {
    return failed(error);
  } finally {
    await Promise.all([loadReviews(project), loadInstructions(project), refreshWaiting(project)]);
  }
}

/** Approves a proposal as the person read it. Nothing is approved if the agent changed it since:
 * the answer is then `INS-301` and the list holds the new text. */
export function approveReview(project: number, review: Review): Promise<Failure | null> {
  return decide(REVIEW_COMMAND.approve, project, review);
}

/** Rejects a proposal; the approved text stays. A new document that is a proposal is deleted. */
export function rejectReview(project: number, review: Review): Promise<Failure | null> {
  return decide(REVIEW_COMMAND.reject, project, review);
}

/** Forgets the setting that was read, for another project (the status bar and the tests). */
export function resetAgentWrite(): void {
  setAgentWrite(null);
  setSettingFailure(null);
}

/** Forgets the proposals (the tests of the screen). */
export function resetReviews(): void {
  setReviews([]);
  setReviewsLoaded(false);
  setReviewsFailure(null);
}

/** The files of the project folder that the import and the export deal with. */
export function readFiles(project: number): Promise<FilesOut> {
  return runCommand<FilesOut>(TRANSFER_COMMAND.files, { project });
}

/** Imports one file as a proposal. Nothing is approved by it. */
export async function importFile(project: number, path: string): Promise<Failure | null> {
  try {
    await runCommand(TRANSFER_COMMAND.import, { project, path });
    return null;
  } catch (error) {
    return failed(error);
  }
}

/** Writes the approved instructions into a file of the project folder. A file that exists is
 * replaced only with `replace`; otherwise the answer says it exists. */
export function exportFile(project: number, file: string, replace: boolean): Promise<ExportOut> {
  return runCommand<ExportOut>(TRANSFER_COMMAND.export, { project, file, replace });
}
