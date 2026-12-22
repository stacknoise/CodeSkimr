import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { pollUnanswered } from "../../shared/api/poll";
import { activeProject } from "../../shared/project/active";
import { COMMAND, STATUS } from "../instructions/consts";
import type { Instruction, ListOut } from "../instructions/types";
import { WAITING_POLL_MS } from "./consts";

const [waiting, setWaiting] = createSignal(0);

/** How many instructions of the open project wait for a decision: proposals of agents for approved
 * text and new documents that only are a proposal. Only the number is kept, never a title or a
 * text: they were written by an agent. */
export const waitingInstructionCount = waiting;

/** What waits in one list: a document that is a proposal itself counts once, any other document
 * counts its proposals (the same rule as the page of the instructions). */
export function countWaiting(list: readonly Instruction[]): number {
  return list.reduce((sum, one) => sum + (one.status === STATUS.proposed ? 1 : one.proposals), 0);
}

/** Reads the list of the project and keeps the number. A failed read keeps the last number; a
 * project that was left meanwhile does not count. */
export async function refreshWaiting(project: number | null): Promise<void> {
  if (project === null) {
    setWaiting(0);
    return;
  }
  try {
    const listed = await runCommand<ListOut>(COMMAND.list, { project });
    if (project === activeProject()) {
      setWaiting(countWaiting(listed.instructions));
    }
  } catch {
    // The last number stays: the next ask corrects it.
  }
}

/** Forgets the number, for a project that was just opened: the number of the one before must not
 * stay on the bell if the first read of the new one fails. */
export function clearWaiting(): void {
  setWaiting(0);
}

/** Asks for the number of the open project over and over, but not while the page is hidden;
 * returns the function that stops it. */
export function watchWaiting(): () => void {
  return pollUnanswered(
    () => (document.hidden ? Promise.resolve() : refreshWaiting(activeProject())),
    WAITING_POLL_MS,
  );
}
