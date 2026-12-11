import { type Segment, segments } from "../explorer/segments";
import type { SourceToken } from "../explorer/types";
import type { FlowNode, PseudoLine } from "./types";
import { LABEL_CHARS } from "./consts";

/** The mark of a cut text. */
const ELLIPSIS = "…";

/** The lines a node marks in the code: its whole block if it heads one, otherwise its own lines. */
function markedLines(node: FlowNode): [number, number] | null {
  if (node.block_first_line != null && node.block_last_line != null) {
    return [node.block_first_line, node.block_last_line];
  }
  if (node.first_line === null || node.last_line === null) {
    return null;
  }
  return [node.first_line, node.last_line];
}

/** The node that a click on `line` (counted from 1) marks: the one with the fewest own lines that
 * covers it, the first of them if several; failing that, the one with the smallest block (the
 * closing line of a block has no node of its own). `null` if no node has the line. */
export function nodeAtLine(nodes: readonly FlowNode[], line: number): number | null {
  const own = smallest(nodes, line, (node) =>
    node.first_line === null || node.last_line === null ? null : [node.first_line, node.last_line],
  );
  return own ?? smallest(nodes, line, markedLines);
}

export function smallest<T>(
  nodes: readonly T[],
  line: number,
  rangeOf: (node: T) => [number, number] | null,
): number | null {
  let best: number | null = null;
  let bestSpan = Number.POSITIVE_INFINITY;
  nodes.forEach((node, index) => {
    const range = rangeOf(node);
    if (range === null) {
      return;
    }
    const span = range[1] - range[0];
    if (line >= range[0] && line <= range[1] && span < bestSpan) {
      best = index;
      bestSpan = span;
    }
  });
  return best;
}

/** The line of the pseudocode that a click on `line` (counted from 1) marks: the one with the
 * fewest lines of code that covers it, the first of them if several; `null` if there is none. */
export function pseudoAtLine(entries: readonly PseudoLine[], line: number): number | null {
  return smallest(entries, line, pseudoRange);
}

/** The lines of code a line of the pseudocode names; `null` if it has no link. */
export function pseudoRange(entry: PseudoLine): [number, number] | null {
  return entry.first_line === null || entry.last_line === null
    ? null
    : [entry.first_line, entry.last_line];
}

/** Whether `line` of the code belongs to the marked line `index` of the pseudocode. */
export function inPseudo(
  entries: readonly PseudoLine[],
  index: number | null,
  line: number,
): boolean {
  const entry = index === null ? undefined : entries[index];
  const range = entry === undefined ? null : pseudoRange(entry);
  return range !== null && line >= range[0] && line <= range[1];
}

/** Whether `line` belongs to the marked node `index`: all lines of its block if it heads one. */
export function inNode(nodes: readonly FlowNode[], index: number | null, line: number): boolean {
  const node = index === null ? undefined : nodes[index];
  const range = node === undefined ? null : markedLines(node);
  return range !== null && line >= range[0] && line <= range[1];
}

/** Whether `line` is a head line of the marked node `index` (the condition or the loop head) and
 * the node marks a whole block, so the head stays emphasised inside it. */
export function inHead(nodes: readonly FlowNode[], index: number | null, line: number): boolean {
  const node = index === null ? undefined : nodes[index];
  return (
    node !== undefined &&
    node.block_first_line != null &&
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
