import { describe, expect, it } from "vitest";
import { SORT_KEY } from "./consts";

describe("the sort keys of the settings (ADR 0157)", () => {
  it("give each table of the screen its own part of the address", () => {
    expect(SORT_KEY.parameters).not.toBe(SORT_KEY.indexers);
  });
});
