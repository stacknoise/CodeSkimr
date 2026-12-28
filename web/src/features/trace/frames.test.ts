import { describe, expect, it } from "vitest";
import { foundCount, listOrder, markedLine, originOf, stepped, symbolOf } from "./frames";
import type { TraceFrame, TraceSymbol } from "./types";

const SYMBOL: TraceSymbol = {
  id: 7,
  name: "Demo.Cart.Total",
  kind: "method",
  path: "Cart.cs",
  first_line: 10,
  last_line: 20,
};

function frame(index: number, status: string, extra: Partial<TraceFrame> = {}): TraceFrame {
  return {
    index,
    name: `Demo.Frame${index}`,
    status,
    basis: null,
    line: null,
    line_in_symbol: false,
    symbol: null,
    candidates: [],
    ...extra,
  };
}

describe("the frames of a stack trace", () => {
  it("lists them from the entry to the failure", () => {
    const frames = [frame(0, "outside"), frame(1, "sure"), frame(2, "outside")];
    expect(listOrder(frames).map((entry) => entry.index)).toEqual([2, 1, 0]);
  });

  it("counts the frames found in the project and picks the newest of them as the origin", () => {
    const frames = [
      frame(0, "outside"),
      frame(1, "probable", { symbol: SYMBOL }),
      frame(2, "sure", { symbol: SYMBOL }),
      frame(3, "not_found"),
    ];
    expect(foundCount(frames)).toBe(2);
    expect(originOf(frames)?.index).toBe(1);
  });

  it("falls back to a frame to choose when nothing is sure, and to none", () => {
    expect(originOf([frame(0, "outside"), frame(1, "choice")])?.index).toBe(1);
    expect(originOf([frame(0, "outside")])).toBeNull();
  });

  it("takes the symbol of the frame or the candidate that was chosen", () => {
    const sure = frame(0, "sure", { symbol: SYMBOL });
    const choice = frame(1, "choice", { candidates: [SYMBOL, { ...SYMBOL, id: 8 }] });
    expect(symbolOf(sure, null)?.id).toBe(7);
    expect(symbolOf(choice, null)).toBeNull();
    expect(symbolOf(choice, 8)?.id).toBe(8);
  });

  it("marks the line only when it lies in the symbol", () => {
    expect(markedLine(frame(0, "sure", { line: 12, line_in_symbol: true }))).toBe(12);
    expect(markedLine(frame(0, "probable", { line: 99, line_in_symbol: false }))).toBeNull();
    expect(markedLine(frame(0, "sure"))).toBeNull();
  });

  it("keeps a step inside the list", () => {
    expect(stepped(0, -1, 3)).toBe(0);
    expect(stepped(2, 1, 3)).toBe(2);
    expect(stepped(1, 1, 3)).toBe(2);
    expect(stepped(0, 1, 0)).toBe(0);
  });
});
