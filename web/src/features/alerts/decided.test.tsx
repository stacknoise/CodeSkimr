import { render, screen } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { openProject } from "../../shared/project/active";
import { DECIDED_KEEP, DECISION } from "./consts";
import { DecidedInstructions } from "./DecidedInstructions";
import { decidedInstructions, recordDecision, resetDecided } from "./decided";

describe("decisions on instructions", () => {
  beforeEach(() => {
    resetDecided();
    openProject(1);
  });

  it("keeps the newest first, for each project, and at most a limit", () => {
    recordDecision(1, "first", DECISION.approved);
    recordDecision(1, "second", DECISION.rejected);
    recordDecision(2, "other project", DECISION.approved);
    expect(decidedInstructions(1).map((entry) => entry.title)).toEqual(["second", "first"]);
    for (let n = 0; n < DECIDED_KEEP + 5; n += 1) {
      recordDecision(3, `t${n}`, DECISION.approved);
    }
    expect(decidedInstructions(3)).toHaveLength(DECIDED_KEEP);
  });

  it("shows each as a line with its result, the title as plain text", () => {
    recordDecision(1, "Use the money type", DECISION.approved);
    recordDecision(1, "<b>x</b>", DECISION.rejected);
    const view = render(() => (
      <ul>
        <DecidedInstructions project={1} />
      </ul>
    ));
    expect(screen.getByText("Use the money type")).toBeTruthy();
    expect(screen.getByText("<b>x</b>")).toBeTruthy();
    expect(view.container.querySelector("b > b")).toBeNull();
    expect(view.container.querySelector('[data-decided-instruction="approved"]')).toBeTruthy();
    expect(view.container.querySelector('[data-decided-instruction="rejected"]')).toBeTruthy();
    expect(screen.getByText(/Instruction approved/)).toBeTruthy();
    expect(screen.getByText(/Instruction rejected/)).toBeTruthy();
  });

  it("survives a reload of the page", () => {
    recordDecision(1, "kept", DECISION.approved);
    vi.resetModules();
    expect(window.localStorage.getItem("codeskimr.decided-instructions")).toContain("kept");
  });
});
