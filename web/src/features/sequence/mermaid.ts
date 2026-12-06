import { MERMAID, SHOW, type Show } from "./consts";
import { place, shortName } from "./layout";
import type { SequenceAnswer } from "./types";

/** The diagram as the text of a Mermaid `sequenceDiagram`; the same calls the picture shows. */
export function mermaidOf(answer: SequenceAnswer, show: Show = SHOW.all): string {
  const placed = place(answer, show);
  const id = (index: number) => `${MERMAID.id}${index}`;
  const heads = placed.participants.map(
    (one, at) => `${MERMAID.indent}${MERMAID.participant} ${id(at)} ${MERMAID.as} ${one.name}`,
  );
  const arrows = placed.calls.map(
    (one) =>
      `${MERMAID.indent}${id(one.call.from)}${one.presumed ? MERMAID.dashed : MERMAID.solid}${id(one.call.to)}${MERMAID.colon}${shortName(one.call.callee.qualified_name)}`,
  );
  return [MERMAID.head, ...heads, ...arrows].join(MERMAID.lineEnd);
}
