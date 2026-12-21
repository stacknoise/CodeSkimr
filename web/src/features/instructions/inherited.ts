import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { COMMAND } from "./consts";
import type { InheritedOut } from "./types";

const [answer, setAnswer] = createSignal<InheritedOut | null>(null);

/** What the open project inherits from its main project and whether it is a main project; `null`
 * until the server answered. */
export const inheritedAnswer = answer;

/** Reads what a project inherits. A failed read only leaves the block out of the page: the list
 * of the project itself is the thing the page is for. */
export async function loadInherited(project: number): Promise<void> {
  try {
    setAnswer(await runCommand<InheritedOut>(COMMAND.inherited, { project }));
  } catch {
    setAnswer(null);
  }
}

/** Forgets the answer (the tests). */
export function resetInherited(): void {
  setAnswer(null);
}
