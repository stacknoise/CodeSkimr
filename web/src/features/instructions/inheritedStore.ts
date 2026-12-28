import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { COMMAND } from "./consts";
import type { InheritedOut, InheritedText } from "./types";

const [answer, setAnswer] = createSignal<InheritedOut | null>(null);

/** What the open project inherits from its main project and whether it is a main project; `null`
 * until the server answered. */
export const inheritedAnswer = answer;

/** The texts the open project inherits, none for a project without a main project. */
export function inheritedTexts(): readonly InheritedText[] {
  return answer()?.inherited?.texts ?? [];
}

/** The project of the newest read: an answer of an older read is not shown. */
let newest = 0;

/** Reads what a project inherits. The old answer goes first, so the block of another project is
 * never shown; a failed read only leaves the block out of the page: the list of the project itself
 * is the thing the page is for. */
export async function loadInherited(project: number): Promise<void> {
  newest = project;
  setAnswer(null);
  try {
    const read = await runCommand<InheritedOut>(COMMAND.inherited, { project });
    if (newest === project) setAnswer(read);
  } catch {
    if (newest === project) setAnswer(null);
  }
}

/** Forgets the answer (the tests). */
export function resetInherited(): void {
  setAnswer(null);
}
