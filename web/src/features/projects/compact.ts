import { createSignal } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { failed, type Failure } from "../explorer/failure";
import { COMMAND_COMPACT, COMPACT_MIN_FREE_SHARE, COMPACT_PHASE } from "./consts";
import type { CompactAnswer, DatabaseSizesAnswer } from "./types";

/** What shrinking the file is at: nothing yet, running, done with the sizes, or refused. */
export type CompactState =
  | { phase: typeof COMPACT_PHASE.idle }
  | { phase: typeof COMPACT_PHASE.running }
  | { phase: typeof COMPACT_PHASE.done; answer: CompactAnswer }
  | { phase: typeof COMPACT_PHASE.failed; failure: Failure };

/** Whether enough of the file is free for shrinking to be worth the time. */
export function worthShrinking(sizes: DatabaseSizesAnswer): boolean {
  const total = sizes.used_bytes + sizes.free_bytes;
  return total > 0 && sizes.free_bytes / total >= COMPACT_MIN_FREE_SHARE;
}

/** The state of shrinking the file of `project` and the call that starts it; `onDone` runs after a
 * success, so that the sizes are measured again. */
export function createCompact(project: () => number, onDone: () => void) {
  const [state, setState] = createSignal<CompactState>({ phase: COMPACT_PHASE.idle });
  const run = async () => {
    setState({ phase: COMPACT_PHASE.running });
    try {
      const answer = await runCommand<CompactAnswer>(COMMAND_COMPACT, { project: project() });
      setState({ phase: COMPACT_PHASE.done, answer });
      onDone();
    } catch (error) {
      setState({ phase: COMPACT_PHASE.failed, failure: failed(error) });
    }
  };
  return { state, run };
}

/** What `createCompact` gives: the state and the call that starts shrinking. */
export type Compact = ReturnType<typeof createCompact>;
