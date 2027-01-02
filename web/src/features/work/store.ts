import { createEffect, createRoot, createSignal } from "solid-js";
import { ApiError } from "../../shared/api/client";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { activeProject } from "../../shared/project/active";
import { COMMAND } from "./consts";
import type { WorkList } from "./works";

const [list, setList] = createSignal<WorkList | null>(null);
/** The project the list in `list` was read for. */
let listed: number | null = null;
const [failure, setFailure] = createSignal<{ code: ErrorCode | null } | null>(null);
const [resumeFailed, setResumeFailed] = createSignal(false);
const [resumeAsked, setResumeAsked] = createSignal(false);

/** The answer of the newest `work.list` of the open project, `null` before it came. A failed read
 * keeps the last good answer of the same project, so the list and the rail item stay. */
export const workList = list;
/** Why the list could not be read, `null` while it can. */
export const workFailure = failure;
/** Whether the last press on "Resume asking" failed. */
export const workResumeFailed = resumeFailed;

/** Whether the last press on "Resume asking" was taken. */
export const workResumeAsked = resumeAsked;

/** Whether the rail shows the area: the setting is on for the open project. A failed read hides it. */
export const workEnabled = (): boolean => list()?.enabled === true;

/** Reads the works of the open project. */
export async function loadWorks(): Promise<void> {
  const project = activeProject();
  if (project === null) {
    setList(null);
    listed = null;
    return;
  }
  try {
    const answer = await runCommand<WorkList>(COMMAND.list, { project });
    if (project === activeProject()) {
      setList(answer);
      listed = project;
      setFailure(null);
    }
  } catch (error) {
    if (project === activeProject()) {
      if (listed !== project) {
        setList(null);
        listed = null;
      }
      setFailure({ code: error instanceof ApiError ? error.code : null });
    }
  }
}

/** Asks the poller to try again after a refused login, then reads the list anew. */
export async function resumeWorks(): Promise<void> {
  const project = activeProject();
  if (project === null) {
    return;
  }
  setResumeFailed(false);
  setResumeAsked(false);
  try {
    await runCommand(COMMAND.resume, { project });
    setResumeAsked(true);
    await loadWorks();
  } catch {
    setResumeFailed(true);
  }
}

/** Switches the following of the branches of the open project (ADR 0316), then reads the list anew. */
export async function setFollow(follow: boolean): Promise<void> {
  const project = activeProject();
  if (project === null) {
    return;
  }
  try {
    await runCommand(COMMAND.followSet, { project, follow });
    await loadWorks();
  } catch (error) {
    setFailure({ code: error instanceof ApiError ? error.code : null });
  }
}

const [dropping, setDropping] = createSignal<{ id: number; name: string } | null>(null);

/** The work the person is asked about before it is dropped, `null` while none is. */
export const workToDrop = dropping;
/** Asks before a work is dropped. */
export const askDrop = setDropping;

/** Ends a work without a merge, then reads the list anew. */
export async function dropWork(work: number): Promise<void> {
  const project = activeProject();
  if (project === null) {
    return;
  }
  try {
    await runCommand(COMMAND.drop, { project, work });
    await loadWorks();
  } catch (error) {
    setFailure({ code: error instanceof ApiError ? error.code : null });
  }
}

/** Starts the reading of the list for the open project; call once, at the start of the app. */
export function followWorks(): void {
  createRoot(() => {
    createEffect(() => {
      activeProject();
      void loadWorks();
    });
  });
}

/** Forgets what was read; for tests. */
export function resetWorks(): void {
  setList(null);
  listed = null;
  setFailure(null);
  setResumeFailed(false);
  setResumeAsked(false);
  setDropping(null);
}
