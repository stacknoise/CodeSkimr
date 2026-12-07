import { runCommand } from "../../shared/api/commands";
import { COMMAND as EXPLAIN } from "../explain/consts";
import type { ExplainAnswer } from "../explain/types";
import { FRAME_FUNCTIONS } from "./consts";
import type { FrameMap } from "./frameLayout";
import { framesOf } from "./frames";
import type { SequenceAnswer } from "./types";

/** The functions whose calls the picture shows: the start and every callee that was followed. */
function functionsOf(answer: SequenceAnswer): number[] {
  const ids = [answer.start.id, ...answer.calls.map((call) => call.caller.id)];
  return [...new Set(ids)].slice(0, FRAME_FUNCTIONS);
}

/** Reads the flow of every function in the picture and takes the frames of its loops and
 * branches (ADR 0197). A function whose code cannot be read (no right to read source, a language
 * without a flow, a changed file) has no frames; the picture is then drawn without them. */
export async function loadFrames(project: number, answer: SequenceAnswer): Promise<FrameMap> {
  const ids = functionsOf(answer);
  const reads = await Promise.allSettled(
    ids.map((symbol) => runCommand<ExplainAnswer>(EXPLAIN.explain, { project, symbol })),
  );
  const frames = new Map<number, ReturnType<typeof framesOf>>();
  reads.forEach((read, at) => {
    const id = ids[at];
    if (id !== undefined && read.status === "fulfilled") {
      frames.set(id, framesOf(read.value.flow));
    }
  });
  return frames;
}
