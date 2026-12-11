import { describe, expect, it } from "vitest";
import { byWeight } from "./weight";

describe("byWeight", () => {
  it("puts the heaviest last, so that it is drawn on top, and keeps equal ones in order", () => {
    const sorted = byWeight([
      { id: "a", count: 5 },
      { id: "b", count: 1 },
      { id: "c", count: 5 },
      { id: "d", count: 3 },
    ]);
    expect(sorted.map((one) => one.id)).toEqual(["b", "d", "a", "c"]);
  });
});
