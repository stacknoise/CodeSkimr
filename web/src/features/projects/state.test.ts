import { describe, expect, it } from "vitest";
import { projectRow } from "../../tests/projectRow";
import { stateOf } from "./state";

describe("the state of a project whose scan runs in another program", () => {
  it.each([
    ["terminal", /console/i],
    ["watch", /watch/i],
    ["mcp", /agent|mcp/i],
  ])("names where it runs (%s)", (origin, text) => {
    const state = stateOf({ ...projectRow(), running: true, running_in: origin }, false);
    expect(state.text).toMatch(text);
  });

  it("keeps the usual words for a scan of the browser", () => {
    const state = stateOf({ ...projectRow(), running: true, running_in: "browser" }, false);
    expect(state.text).not.toMatch(/console/i);
  });
});
