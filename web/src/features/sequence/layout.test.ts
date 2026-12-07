import { describe, expect, it } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import { FRAME, GEOMETRY, SHOW } from "./consts";
import { tabWidth } from "./SequenceSvg";
import { clipEnd, clipStart, place, shortName } from "./layout";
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
  caller = 1,
  line = number,
): CallOut {
  return {
    number,
    depth,
    from,
    to,
    caller: at(caller, "A.Start"),
    callee: at(10 + number, name),
    path: "a.cs",
    line,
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

  it("answers a certain call between two columns after the calls nested in it", () => {
    const placed = place(ANSWER, SHOW.all);
    expect(placed.returns.map((one) => one.number)).toEqual([1]);
    const back = placed.returns[0]!;
    expect(back.y).toBeGreaterThan(placed.calls[1]!.y);
    expect(back.y).toBeLessThan(placed.calls[2]!.y);
    expect(back.fromX).toBe(placed.calls[0]!.toX);
    expect(back.toX).toBe(placed.calls[0]!.fromX);
    expect(placed.steps.map((step) => step.kind)).toEqual(["call", "call", "back", "call"]);
  });

  it("makes a bar for the start and one for each call, spanning the calls nested in it", () => {
    const placed = place(ANSWER, SHOW.all);
    expect(placed.bars).toHaveLength(4);
    const first = placed.bars[1]!;
    expect(first.bottom).toBeGreaterThan(placed.calls[1]!.y);
  });
});

describe("frames", () => {
  it("puts a frame around the calls on the lines of a loop, down to the return of the last one", () => {
    const frames = new Map([[1, [{ kind: "loop" as const, first: 1, last: 1 }]]]);
    const placed = place(ANSWER, SHOW.all, frames);
    expect(placed.frames).toHaveLength(1);
    const frame = placed.frames[0]!;
    expect(frame.kind).toBe("loop");
    expect(frame.y).toBeLessThan(placed.calls[0]!.y);
    expect(frame.y + frame.height).toBeGreaterThan(placed.returns[0]!.y);
    expect(frame.y + frame.height).toBeLessThan(placed.calls[2]!.y);
  });

  it("has no frame for a function without a flow", () => {
    expect(place(ANSWER, SHOW.all).frames).toHaveLength(0);
  });
});

describe("nested frames and the same callee", () => {
  const two: SequenceAnswer = {
    ...ANSWER,
    calls: [
      call(1, 1, 0, 1, "Shop.B.Get", false, 1, 5),
      call(2, 1, 0, 1, "Shop.B.Get", false, 1, 6),
    ],
  };

  it("draws a frame for the if inside the loop, and the loop around both calls", () => {
    const frames = new Map([
      [
        1,
        [
          { kind: "loop" as const, first: 4, last: 7 },
          { kind: "if" as const, first: 6, last: 6 },
        ],
      ],
    ]);
    const placed = place(two, SHOW.all, frames);
    const loop = placed.frames.find((one) => one.kind === "loop")!;
    const inner = placed.frames.find((one) => one.kind === "if")!;
    expect(loop.y).toBeLessThan(inner.y);
    expect(loop.y + loop.height).toBeGreaterThanOrEqual(inner.y + inner.height);
    expect(loop.x).toBeLessThanOrEqual(inner.x);
    expect(inner.y).toBeGreaterThan(placed.calls[0]!.y);
    const text = mermaidOf(two, SHOW.all, frames)
      .split("\n")
      .map((line) => line.trim());
    expect(text.filter((line) => line === "end")).toHaveLength(2);
    expect(text.indexOf("loop repeat")).toBeLessThan(text.indexOf("opt if"));
    expect(text.lastIndexOf("end")).toBe(text.length - 1);
  });

  it("frames a callee only under the walk whose function has the frame", () => {
    const answer: SequenceAnswer = {
      ...ANSWER,
      calls: [
        call(1, 1, 0, 1, "Shop.B.Get", false, 1, 1),
        call(2, 2, 1, 2, "Shop.C.Send", false, 11, 10),
        call(3, 1, 0, 2, "Shop.C.Send", false, 1, 2),
      ],
    };
    const frames = new Map([[11, [{ kind: "loop" as const, first: 10, last: 10 }]]]);
    const placed = place(answer, SHOW.all, frames);
    expect(placed.frames).toHaveLength(1);
    const frame = placed.frames[0]!;
    expect(frame.y).toBeLessThan(placed.calls[1]!.y);
    expect(frame.y + frame.height).toBeLessThan(placed.calls[2]!.y);
  });
});

describe("shortName and mermaidOf", () => {
  it("takes the last segment of a qualified name", () => {
    expect(shortName("Shop.B.Get")).toBe("Get");
    expect(shortName("crate::orders::place")).toBe("place");
  });

  it("wraps the calls of a frame in a Mermaid block", () => {
    const frames = new Map([[1, [{ kind: "loop" as const, first: 1, last: 1 }]]]);
    const lines = mermaidOf(ANSWER, SHOW.all, frames).split("\n");
    const open = lines.findIndex((line) => line.trim() === "loop repeat");
    const close = lines.findIndex((line) => line.trim() === "end");
    expect(open).toBeGreaterThan(0);
    expect(close).toBeGreaterThan(open);
    expect(lines[open + 1]).toContain("P0->>P1: Get");
    expect(lines[close - 1]).toContain("return");
  });

  it("writes a dashed open arrow for a presumed call and a way back for a certain one", () => {
    const text = mermaidOf(ANSWER);
    expect(text).toContain("sequenceDiagram");
    expect(text).toContain("participant P1 as B");
    expect(text).toContain("P0->>P1: Get");
    expect(text).toContain("P0--)P2: Send");
    expect(text).toContain("P1-->>P0: return");
  });
});

describe("clipping the texts of a column head", () => {
  it("keeps the end of a path and the beginning of a name, with a mark where it cut", () => {
    expect(clipStart("a.very.long.module.path.here", 10, "…")).toBe("…path.here");
    expect(clipStart("short", 10, "…")).toBe("short");
    expect(clipEnd("AVeryLongClassName", 10, "…")).toBe("AVeryLong…");
    expect(clipEnd("Short", 10, "…")).toBe("Short");
  });
});

describe("the tab of a frame", () => {
  it("is as wide as its word and never narrower than the smallest tab", () => {
    setLanguage("de");
    expect(tabWidth(FRAME.loop)).toBeGreaterThan(tabWidth(FRAME.then));
    expect(tabWidth(FRAME.loop)).toBeGreaterThan(GEOMETRY.frameTab * 1.5);
    setLanguage("en");
    expect(tabWidth(FRAME.then)).toBe(GEOMETRY.frameTab);
  });
});
