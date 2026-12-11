import type { SourceToken } from "../explorer/types";

/** A node of the flow graph (`NodeOut` in crates/app/src/ui_commands/symbol_explain.rs). */
export interface FlowNode {
  kind: "start" | "step" | "decision" | "loop" | "guard" | "return" | "throw" | "end" | "folded";
  /** First line of the node in the file, counted from 1; `null` for the start and the end. */
  first_line: number | null;
  last_line: number | null;
  /** First line of the whole block a decision, loop or guard heads (with its closing line); absent
   * or `null` for the other nodes. */
  block_first_line?: number | null;
  block_last_line?: number | null;
}

/** An edge of the flow graph. */
export interface FlowEdge {
  from: number;
  to: number;
  kind: "next" | "yes" | "no" | "case" | "handler" | "back";
}

/** The answer of `symbols.explain` (docs/explain.md). */
export interface ExplainAnswer {
  mode: string;
  symbol: number;
  name: string;
  kind: string;
  language: string;
  stale: boolean | null;
  path: string;
  first_line: number;
  last_line: number;
  lines: string[];
  truncated: boolean;
  tokens: SourceToken[];
  flow: {
    nodes: FlowNode[];
    edges: FlowEdge[];
    max_nodes: number;
  };
}

/** A line of the pseudocode of the AI (`PseudoLine` in crates/app/src/ui_commands): the lines of
 * the code it describes, counted from 1 in the file; `null` if the AI named lines that are not part
 * of the symbol. */
export interface PseudoLine {
  first_line: number | null;
  last_line: number | null;
  text: string;
}
