import { describe, expect, it } from "vitest";
import { SHOW } from "./consts";
import { place, shortName } from "./layout";
import { mermaidOf } from "./mermaid";
import type { CallOut, PlaceOut, SequenceAnswer } from "./types";

const at = (id: number, name: string): PlaceOut => ({
  id,
  qualified_name: name,
  kind: "method",
  layer: null,
});

function call(
  number: number,
  depth: number,
  from: number,
  to: number,
  name: string,
  probable = false,
): CallOut {
  return {
    number,
    depth,
    from,
    to,
    caller: at(1, "A.Start"),
    callee: at(10 + number, name),
    path: "a.cs",
    line: number,
    confidence: probable ? "probable" : "certain",
    verified: false,
    candidates: probable ? [at(99, "B.X"), at(98, "C.X")] : [],
  };
}

const ANSWER: SequenceAnswer = {
  snapshot: 1,
  start: at(1, "Shop.A.Start"),
  depth: 3,
  participants: [
    { key: "Shop.A", name: "A", module: "Shop" },
    { key: "Shop.B", name: "B", module: "Shop" },
    { key: "Shop.C", name: "C", module: "Shop" },
  ],
  calls: [
    call(1, 1, 0, 1, "Shop.B.Get"),
    call(2, 2, 1, 1, "Shop.B.Inner"),
    call(3, 1, 0, 2, "Shop.C.Send", true),
  ],
  cut: 0,
};

describe("place", () => {
  it("puts the arrows in rows from top to bottom in the order of the calls", () => {
    const placed = place(ANSWER, SHOW.all);
    expect(placed.calls.map((one) => one.call.number)).toEqual([1, 2, 3]);
    const ys = placed.calls.map((one) => one.y);
    expect([...ys].sort((a, b) => a - b)).toEqual(ys);
    expect(placed.calls[1]?.self).toBe(true);
    expect(placed.calls[2]?.presumed).toBe(true);
  });

  it("drops presumed calls and the column only they touch when only checked ones are shown", () => {
    const placed = place(ANSWER, SHOW.checked);
    expect(placed.calls).toHaveLength(2);
    expect(placed.participants.map((one) => one.name)).toEqual(["A", "B"]);
  });

  it("makes a bar for the start and one for each call, spanning the calls nested in it", () => {
    const placed = place(ANSWER, SHOW.all);
    expect(placed.bars).toHaveLength(4);
    const first = placed.bars[1]!;
    expect(first.bottom).toBeGreaterThan(placed.calls[1]!.y);
  });
});

describe("shortName and mermaidOf", () => {
  it("takes the last segment of a qualified name", () => {
    expect(shortName("Shop.B.Get")).toBe("Get");
    expect(shortName("crate::orders::place")).toBe("place");
  });

  it("writes a dashed arrow for a presumed call", () => {
    const text = mermaidOf(ANSWER);
    expect(text).toContain("sequenceDiagram");
    expect(text).toContain("participant P1 as B");
    expect(text).toContain("P0->>P1: Get");
    expect(text).toContain("P0-->>P2: Send");
  });
});
