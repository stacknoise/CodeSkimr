import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { COMMAND } from "./consts";
import type { PossibleOut, PossibleListOut } from "./types";

const [list, setList] = createSignal<PossibleOut[]>([]);
/** Counts the reads, so that an answer for a project that is no longer shown is dropped. */
let latest = 0;

/** The possible violations of the project, rule by rule; empty until the server has read them. */
export const possibleViolations = list;

/** Reads the possible violations. They come after the rules themselves; a failure only leaves the
 * list out, the rules are already on the screen. */
export async function loadPossible(project: number, quiet = false): Promise<void> {
  const mine = ++latest;
  if (!quiet) {
    setList([]);
  }
  try {
    const read = await runCommand<PossibleListOut>(COMMAND.possible, { project });
    if (mine === latest) {
      setList(read.violations ?? []);
    }
  } catch {
    // Without the list nothing is shown; the counted rules do not depend on it.
  }
}

/** Forgets what was read, when the screen is left. */
export function resetPossible(): void {
  latest += 1;
  setList([]);
}
