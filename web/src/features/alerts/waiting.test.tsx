import { fireEvent, render, screen } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { openProject } from "../../shared/project/active";
import type { Instruction } from "../instructions/types";
import { WAITING_POLL_MS } from "./consts";
import { WaitingInstructions } from "./WaitingInstructions";
import {
  clearWaiting,
  countWaiting,
  refreshWaiting,
  waitingInstructionCount,
  watchWaiting,
} from "./waiting";

const run = vi.hoisted(() => vi.fn());
const go = vi.hoisted(() => vi.fn());
vi.mock("../../shared/api/commands", () => ({ runCommand: run }));
vi.mock("../../app/router", () => ({ navigate: go }));

function row(status: string, proposals: number): Instruction {
  return { id: 1, status, proposals } as Instruction;
}

describe("instructions that wait for approval", () => {
  beforeEach(() => {
    run.mockReset();
    go.mockReset();
    openProject(1);
  });

  it("counts a proposed document once and the proposals of an approved one", () => {
    expect(countWaiting([row("proposed", 0), row("approved", 2), row("approved", 0)])).toBe(3);
  });

  it("keeps the number of the open project and clears it without a project", async () => {
    run.mockResolvedValue({ instructions: [row("approved", 2)] });
    await refreshWaiting(1);
    expect(waitingInstructionCount()).toBe(2);
    await refreshWaiting(null);
    expect(waitingInstructionCount()).toBe(0);
  });

  it("keeps the last number when a read fails", async () => {
    run.mockResolvedValueOnce({ instructions: [row("proposed", 0)] });
    await refreshWaiting(1);
    run.mockRejectedValueOnce(new Error("down"));
    await refreshWaiting(1);
    expect(waitingInstructionCount()).toBe(1);
  });

  it("forgets the number of the project before when it is cleared", async () => {
    run.mockResolvedValueOnce({ instructions: [row("approved", 2)] });
    await refreshWaiting(1);
    clearWaiting();
    run.mockRejectedValueOnce(new Error("down"));
    await refreshWaiting(2);
    expect(waitingInstructionCount()).toBe(0);
  });

  it("asks again and again while the page is shown, and not while it is hidden", async () => {
    vi.useFakeTimers();
    run.mockResolvedValue({ instructions: [] });
    const stop = watchWaiting();
    await vi.advanceTimersByTimeAsync(WAITING_POLL_MS);
    expect(run).toHaveBeenCalledTimes(1);
    const hidden = vi.spyOn(document, "hidden", "get").mockReturnValue(true);
    await vi.advanceTimersByTimeAsync(WAITING_POLL_MS);
    expect(run).toHaveBeenCalledTimes(1);
    hidden.mockRestore();
    stop();
    vi.useRealTimers();
  });

  it("draws nothing without proposals and a button to the page with them", async () => {
    run.mockResolvedValue({ instructions: [] });
    await refreshWaiting(1);
    const view = render(() => <WaitingInstructions />);
    expect(view.container.querySelector("[data-waiting-instructions]")).toBeNull();
    run.mockResolvedValue({ instructions: [row("approved", 2)] });
    await refreshWaiting(1);
    fireEvent.click(await screen.findByRole("button"));
    expect(go).toHaveBeenCalledWith("/instructions");
  });
});
