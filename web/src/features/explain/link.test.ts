import { describe, expect, it } from "vitest";
import { inNode, labelOf, linePieces, nodeAtLine } from "./link";
import type { FlowNode } from "./types";

const node = (kind: FlowNode["kind"], first: number | null, last: number | null): FlowNode => ({
  kind,
  first_line: first,
  last_line: last,
});

const NODES = [
  node("start", null, null),
  node("loop", 7, 12),
  node("step", 9, 9),
  node("end", null, null),
];

describe("nodeAtLine", () => {
  it("finds the node with the fewest lines that covers the line", () => {
    expect(nodeAtLine(NODES, 9)).toBe(2);
    expect(nodeAtLine(NODES, 8)).toBe(1);
  });

  it("finds nothing for a line no node has, and never the start or the end", () => {
    expect(nodeAtLine(NODES, 3)).toBeNull();
    expect(nodeAtLine([node("start", null, null)], 1)).toBeNull();
  });
});

describe("inNode", () => {
  it("tells whether a line belongs to the chosen node", () => {
    expect(inNode(NODES, 1, 10)).toBe(true);
    expect(inNode(NODES, 2, 10)).toBe(false);
    expect(inNode(NODES, null, 10)).toBe(false);
    expect(inNode(NODES, 0, 10)).toBe(false);
  });
});

describe("labelOf", () => {
  const lines = ["  foreach (var price in prices)", "  {", "    sum += price;"];
  it("shows the trimmed first line of a node", () => {
    expect(labelOf(node("step", 12, 12), lines, 10)).toBe("sum += price;");
  });

  it("cuts a long line and shows nothing for the start", () => {
    expect(labelOf(node("loop", 10, 11), lines, 10)).toBe("foreach (var price in pri…");
    expect(labelOf(node("start", null, null), lines, 10)).toBe("");
  });
});

describe("linePieces", () => {
  it("cuts every line at the edges of its coloured runs", () => {
    const pieces = linePieces(["var x"], [{ line: 0, start: 0, end: 3, class: "keyword" }]);
    expect(pieces[0]?.map((piece) => piece.text)).toEqual(["var", " x"]);
    expect(pieces[0]?.[0]?.tokenClass).toBe("keyword");
  });
});
