import { describe, expect, it } from "vitest";
import { projectRow } from "../../tests/projectRow";
import { noteLevel2Progress, noteLevel2Start, resetLevel2Runs } from "./level2run";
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

describe("the state of a project whose stage 1 is over", () => {
  const row = () => ({ ...projectRow(), running: true, running_in: "browser" });

  it("says that stage 2 runs once the stream told of a pass", () => {
    noteLevel2Progress(row().id, { language: "typescript", stage: "level2_running" });
    expect(stateOf(row(), false).text).toMatch(/stage 2/i);
    resetLevel2Runs();
  });

  it("says that stage 2 runs when this tab's scan returned with stage 2 started", () => {
    noteLevel2Start(row().id, { state: "started" });
    expect(stateOf(row(), false).text).toMatch(/stage 2/i);
    expect(stateOf(row(), true).text).not.toMatch(/stage 2/i);
    resetLevel2Runs();
  });
});
