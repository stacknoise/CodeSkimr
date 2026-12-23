import { describe, expect, it } from "vitest";
import { highlightChanges, setHighlightChanges } from "./preference";
import { HIGHLIGHT_OFF, HIGHLIGHT_STORAGE_KEY } from "./consts";

describe("highlightChanges", () => {
  it("is on by default, and a choice is kept in the browser", () => {
    expect(highlightChanges()).toBe(true);
    setHighlightChanges(false);
    expect(highlightChanges()).toBe(false);
    expect(window.localStorage.getItem(HIGHLIGHT_STORAGE_KEY)).toBe(HIGHLIGHT_OFF);
    setHighlightChanges(true);
    expect(window.localStorage.getItem(HIGHLIGHT_STORAGE_KEY)).toBeNull();
  });
});
