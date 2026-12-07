import { MERMAID, SHOW, STEP, type Show } from "./consts";
import type { FrameMap, PlacedFrame } from "./frameLayout";
import { type Placed, place, shortName, type Step } from "./layout";
import type { SequenceAnswer } from "./types";

/** The line of a step: an arrow forth, or the arrow back. */
function arrow(step: Step, id: (index: number) => string): string {
  if (step.kind === STEP.back) {
    return `${id(step.call.call.to)}${MERMAID.back}${id(step.call.call.from)}${MERMAID.colon}${MERMAID.backText}`;
  }
  const one = step.call;
  const kind = one.presumed ? MERMAID.presumed : MERMAID.solid;
  return `${id(one.call.from)}${kind}${id(one.call.to)}${MERMAID.colon}${shortName(one.call.callee.qualified_name)}`;
}

/** The first and the last row of a frame, by the rows of the steps. */
function rowsOf(placed: Placed, frame: PlacedFrame): [number, number] {
  const inside = placed.steps.flatMap((step, at) => {
    const y = step.kind === STEP.back ? step.back.y : step.call.y;
    return y > frame.y && y < frame.y + frame.height ? [at] : [];
  });
  return [Math.min(...inside), Math.max(...inside)];
}

/** The diagram as the text of a Mermaid `sequenceDiagram`; the same calls the picture shows. */
export function mermaidOf(
  answer: SequenceAnswer,
  show: Show = SHOW.all,
  frames: FrameMap = new Map(),
): string {
  const placed = place(answer, show, frames);
  const id = (index: number) => `${MERMAID.id}${index}`;
  const heads = placed.participants.map(
    (one, at) => `${MERMAID.indent}${MERMAID.participant} ${id(at)} ${MERMAID.as} ${one.name}`,
  );
  const spans = placed.frames
    .map((frame) => ({ frame, rows: rowsOf(placed, frame) }))
    .sort((a, b) => a.rows[0] - b.rows[0] || b.rows[1] - a.rows[1]);
  const lines = placed.steps.flatMap((step, at) => [
    ...spans
      .filter((span) => span.rows[0] === at)
      .map((span) => `${MERMAID.indent}${MERMAID.block[span.frame.kind]}`),
    `${MERMAID.indent}${arrow(step, id)}`,
    ...spans.filter((span) => span.rows[1] === at).map(() => `${MERMAID.indent}${MERMAID.close}`),
  ]);
  return [MERMAID.head, ...heads, ...lines].join(MERMAID.lineEnd);
}
