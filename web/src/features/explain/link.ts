import { type Segment, segments } from "../explorer/segments";
import type { SourceToken } from "../explorer/types";
import type { FlowNode } from "./types";
import { LABEL_CHARS } from "./consts";

/** The mark of a cut text. */
const ELLIPSIS = "…";

/** The node whose lines cover `line` (counted from 1): the one with the fewest lines, the first
 * of them if several; `null` if no node has the line. */
export function nodeAtLine(nodes: readonly FlowNode[], line: number): number | null {
  let best: number | null = null;
  let bestSpan = Number.POSITIVE_INFINITY;
  nodes.forEach((node, index) => {
    if (node.first_line === null || node.last_line === null) {
      return;
    }
    const span = node.last_line - node.first_line;
    if (line >= node.first_line && line <= node.last_line && span < bestSpan) {
      best = index;
      bestSpan = span;
    }
  });
  return best;
}

/** Whether `line` belongs to the node `index`. */
export function inNode(nodes: readonly FlowNode[], index: number | null, line: number): boolean {
  const node = index === null ? undefined : nodes[index];
  return (
    node !== undefined &&
    node.first_line !== null &&
    node.last_line !== null &&
    line >= node.first_line &&
    line <= node.last_line
  );
}

/** The text of the first line of a node, trimmed and cut; empty for a node without lines. */
export function labelOf(node: FlowNode, lines: readonly string[], firstLine: number): string {
  if (node.first_line === null) {
    return "";
  }
  const text = (lines[node.first_line - firstLine] ?? "").trim();
  return text.length > LABEL_CHARS ? `${text.slice(0, LABEL_CHARS - 1)}${ELLIPSIS}` : text;
}

/** The pieces of every line, coloured by its tokens; a line is one list of pieces. */
export function linePieces(lines: readonly string[], tokens: readonly SourceToken[]): Segment[][] {
  return lines.map((line, index) =>
    segments(
      [line],
      [],
      tokens.filter((token) => token.line === index).map((token) => ({ ...token, line: 0 })),
    ),
  );
}
