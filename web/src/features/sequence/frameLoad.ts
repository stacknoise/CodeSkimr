import { ApiError } from "../../shared/api/client";
import { runCommand } from "../../shared/api/commands";
import { COMMAND as EXPLAIN } from "../explain/consts";
import type { ExplainAnswer } from "../explain/types";
import { DENIED, FRAME_FUNCTIONS } from "./consts";
import type { FrameMap } from "./frameLayout";
import { type Frame, framesOf } from "./frames";
import type { SequenceAnswer } from "./types";

/** The functions whose calls the picture shows: the start and every callee that was followed. */
function functionsOf(answer: SequenceAnswer): number[] {
  const ids = [answer.start.id, ...answer.calls.map((call) => call.caller.id)];
  return [...new Set(ids)].slice(0, FRAME_FUNCTIONS);
}

/** The frames of one function, `null` if its flow cannot be read; `denied` is set when the right
 * to read source is missing, which holds for every function. */
async function read(
  project: number,
  symbol: number,
  denied: { value: boolean },
): Promise<Frame[] | null> {
  try {
    const flow = await runCommand<ExplainAnswer>(EXPLAIN.explain, { project, symbol });
    return framesOf(flow.flow);
  } catch (error) {
    denied.value = error instanceof ApiError && error.code === DENIED;
    return null;
  }
}

/** Reads the flow of every function in the picture and takes the frames of its loops and
 * branches (ADR 0197). A function whose code cannot be read (a language without a flow, a changed
 * file) has no frames; the picture is then drawn without them. The start is read first: without
 * the right to read source the other functions are not asked at all. */
export async function loadFrames(project: number, answer: SequenceAnswer): Promise<FrameMap> {
  const [first, ...rest] = functionsOf(answer);
  const frames = new Map<number, Frame[]>();
  const denied = { value: false };
  if (first === undefined) {
    return frames;
  }
  const own = await read(project, first, denied);
  if (own !== null) {
    frames.set(first, own);
  }
  if (denied.value) {
    return frames;
  }
  const others = await Promise.all(rest.map((symbol) => read(project, symbol, denied)));
  rest.forEach((symbol, at) => {
    const found = others[at];
    if (found !== null && found !== undefined) {
      frames.set(symbol, found);
    }
  });
  return frames;
}
