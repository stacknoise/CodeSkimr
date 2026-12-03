import { describe, expect, it } from "vitest";
import { readCompareAddress, sideOf, sideText, writeCompareAddress } from "./address";

const PLACE = { path: "src/a b/Order.cs", first_line: 12, last_line: 30 };

describe("address of the compare screen (ADR 0157)", () => {
  it("turns a symbol and a place into text and back", () => {
    expect(sideText({ symbol: 4 })).toBe("4");
    expect(sideOf("4")).toEqual({ symbol: 4 });
    expect(sideText(PLACE)).toBe("src/a b/Order.cs:12-30");
    expect(sideOf(sideText(PLACE))).toEqual(PLACE);
  });

  it("takes no side from text that is not one", () => {
    for (const text of [null, "", "x", "a.cs:1", "a.cs:x-2", ":1-2"]) {
      expect(sideOf(text)).toBeNull();
    }
  });

  it("starts with the defaults from an empty query and needs both sides", () => {
    const empty = readCompareAddress(new URLSearchParams());
    expect(empty).toMatchObject({ left: null, right: null, ignoreWhiteSpace: false, marks: true });
    expect(readCompareAddress(new URLSearchParams("a=4")).left).toBeNull();
  });

  it("writes the question, reads it back and leaves defaults out", () => {
    window.history.replaceState(null, "", "/compare");
    const now = {
      left: { symbol: 4 },
      right: PLACE,
      snapshot: 9,
      ignoreWhiteSpace: true,
      marks: false,
    };
    writeCompareAddress(now);
    expect(readCompareAddress()).toEqual(now);
    writeCompareAddress({ ...now, left: PLACE, snapshot: 9, ignoreWhiteSpace: false, marks: true });
    expect(window.location.search).not.toContain("scan=");
    expect(window.location.search).not.toContain("ws=");
    expect(window.location.search).not.toContain("plain=");
  });
});
