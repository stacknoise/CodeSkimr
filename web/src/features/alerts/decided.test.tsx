import { render, screen } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { openProject } from "../../shared/project/active";
import { DECISION } from "./consts";
import { DecidedInstructions } from "./DecidedInstructions";
import { decidedInstructions, loadDecided, resetDecided } from "./decided";

const run = vi.hoisted(() => vi.fn());
vi.mock("../../shared/api/commands", () => ({ runCommand: run }));

const MS = 1000;

function answer(...entries: { title: unknown; result: unknown; at: unknown }[]) {
  run.mockResolvedValue({ schema: 1, decisions: entries });
}

describe("decisions on instructions", () => {
  beforeEach(() => {
    run.mockReset();
    resetDecided();
    openProject(1);
  });

  it("are read from the server for each project, newest first as the server sent them", async () => {
    answer(
      { title: "second", result: "rejected", at: 20 * MS },
      { title: "first", result: "approved", at: 10 * MS },
    );
    await loadDecided(1);
    expect(run).toHaveBeenCalledWith("instructions.decided", { project: 1 });
    expect(decidedInstructions(1).map((entry) => entry.title)).toEqual(["second", "first"]);
    expect(decidedInstructions(1)[0]?.at).toBe(20);
    expect(decidedInstructions(2)).toHaveLength(0);
  });

  it("show each as a line with its result, the title as plain text", async () => {
    answer(
      { title: "Use the money type", result: "approved", at: 1 * MS },
      { title: "<b>x</b>", result: "rejected", at: 2 * MS },
    );
    await loadDecided(1);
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

  it("ignore entries of a wrong shape and keep the last list when a read fails", async () => {
    answer(
      { title: "kept\u202E", result: DECISION.approved, at: MS },
      { title: 5, result: "approved", at: 1 },
      { title: "x", result: "evil", at: 1 },
    );
    await loadDecided(1);
    expect(decidedInstructions(1).map((entry) => entry.title)).toEqual(["kept"]);
    run.mockRejectedValue(new Error("offline"));
    await loadDecided(1);
    expect(decidedInstructions(1)).toHaveLength(1);
  });
});
