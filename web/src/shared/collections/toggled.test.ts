import { describe, expect, it } from "vitest";
import { withMember } from "./toggled";

describe("withMember", () => {
  it("adds and removes a value without touching the original", () => {
    const original = new Set([1]);
    expect([...withMember(original, 2, true)]).toEqual([1, 2]);
    expect([...withMember(original, 1, false)]).toEqual([]);
    expect([...original]).toEqual([1]);
  });
});
