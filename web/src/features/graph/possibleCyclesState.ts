import { createResource, createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { POSSIBLE_CYCLES_COMMAND } from "./consts";
import type { PossibleCycle } from "./types";

const [shown, setShown] = createSignal(true);

/** Whether the list of possible cycles is shown under the cycles (switch of the toolbar). */
export const possibleCyclesShown = shown;
/** Shows or hides the list of possible cycles. */
export const setPossibleCyclesShown = setShown;

/** What `graph.possible_cycles` asks for: the project, the depth of the map and the scan. */
export interface PossibleKey {
  project: number;
  depth: number;
  snapshot: number | null;
}

/** Reads the possible cycles; a failure leaves the list out, the counted cycles do not depend on
 * it. */
async function read(key: PossibleKey): Promise<PossibleCycle[]> {
  try {
    const answer = await runCommand<{ cycles: PossibleCycle[] }>(POSSIBLE_CYCLES_COMMAND, {
      project: key.project,
      depth: key.depth,
    });
    return answer.cycles;
  } catch {
    return [];
  }
}

/** The possible cycles for a key that changes with the project, the depth and the scan. */
export function createPossibleCycles(key: () => PossibleKey) {
  return createResource(() => (shown() ? key() : false), read);
}
