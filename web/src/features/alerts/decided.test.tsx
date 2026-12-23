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

  it("survives a reload of the page and ignores entries of a wrong shape", async () => {
    recordDecision(1, "kept\u202E", DECISION.approved);
    const stored = JSON.parse(
      window.localStorage.getItem("codeskimr.decided-instructions") ?? "{}",
    );
    stored["1"].push(
      { title: 5, result: "approved", at: 1 },
      { title: "x", result: "evil", at: 1 },
      null,
    );
    window.localStorage.setItem("codeskimr.decided-instructions", JSON.stringify(stored));
    vi.resetModules();
    const fresh = await import("./decided");
    expect(fresh.decidedInstructions(1).map((entry) => entry.title)).toEqual(["kept"]);
  });
});
