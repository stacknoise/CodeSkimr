import { fireEvent, render, screen } from "@solidjs/testing-library";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { openProject } from "../../shared/project/active";
import { openReviews, resetReviews } from "../instructions/store";
import { applyRequest, takeRequestedReview } from "../instructions/state";
import { WAITING_POLL_MS } from "./consts";
import { plainTitle } from "./title";
import { WaitingInstructions } from "./WaitingInstructions";
import { clearWaiting, refreshWaiting, waitingInstructionCount, watchWaiting } from "./waiting";

const run = vi.hoisted(() => vi.fn());
const go = vi.hoisted(() => vi.fn());
vi.mock("../../shared/api/commands", () => ({ runCommand: run }));
vi.mock("../../app/router", () => ({ navigate: go }));

function instruction(id: number, title: string, status: string, proposals: number) {
  return { id, title, status, proposals, text_bytes: 1, scope: { kind: "project", name: "" } };
}
const PROPOSAL = (id: number) => ({
  id,
  title: `Proposal ${id}`,
  text: "t",
  revision: 1,
  base_revision: 1,
  author_name: "agent",
  created: 1,
});

/** The server of the tests: one approved document with two proposals and one proposed document. */
function serve(): void {
  run.mockImplementation((command: string, input: { id?: number }) => {
    if (command === "instructions.list") {
      return Promise.resolve({
        instructions: [
          instruction(1, "Style", "approved", 2),
          instruction(2, "New rule", "proposed", 0),
        ],
      });
    }
    const one =
      input.id === 1
        ? instruction(1, "Style", "approved", 2)
        : instruction(2, "New rule", "proposed", 0);
    return Promise.resolve({
      instruction: { ...one, revision: 1 },
      proposals: input.id === 1 ? [PROPOSAL(7), PROPOSAL(8)] : [],
    });
  });
}

describe("instructions that wait for approval", () => {
  beforeEach(() => {
    run.mockReset();
    go.mockReset();
    resetReviews();
    openProject(1);
  });

  it("has one entry for each proposal and each new document", async () => {
    serve();
    await refreshWaiting(1);
    expect(waitingInstructionCount()).toBe(3);
  });

  it("keeps the entries when a read fails and clears them for another project", async () => {
    serve();
    await refreshWaiting(1);
    run.mockRejectedValue(new Error("down"));
    await refreshWaiting(1);
    expect(waitingInstructionCount()).toBe(3);
    clearWaiting();
    await refreshWaiting(2);
    expect(waitingInstructionCount()).toBe(0);
  });

  it("asks again and again while the page is shown, and not while it is hidden", async () => {
    vi.useFakeTimers();
    run.mockResolvedValue({ instructions: [] });
    const stop = watchWaiting();
    await vi.advanceTimersByTimeAsync(WAITING_POLL_MS);
    const asked = run.mock.calls.length;
    expect(asked).toBeGreaterThan(0);
    const hidden = vi.spyOn(document, "hidden", "get").mockReturnValue(true);
    await vi.advanceTimersByTimeAsync(WAITING_POLL_MS);
    expect(run).toHaveBeenCalledTimes(asked);
    hidden.mockRestore();
    stop();
    vi.useRealTimers();
  });

  it("shows a line with the title for each, and a click leads to exactly that proposal", async () => {
    serve();
    await refreshWaiting(1);
    render(() => (
      <ul>
        <WaitingInstructions />
      </ul>
    ));
    expect(screen.getByText("Proposal 7")).toBeTruthy();
    expect(screen.getByText("Proposal 8")).toBeTruthy();
    expect(screen.getByText("New rule")).toBeTruthy();
    fireEvent.click(screen.getAllByRole("button")[1] as HTMLElement);
    expect(go).toHaveBeenCalledWith("/instructions");
    await applyRequest(1);
    expect(takeRequestedReview()).toBe("1-8");
  });

  it("keeps the same objects when the list is read again, so that a shown proposal keeps its state", async () => {
    serve();
    await refreshWaiting(1);
    const before = openReviews();
    await refreshWaiting(1);
    expect(openReviews()).toBe(before);
  });

  it("takes control and direction characters out of a title and shows markup as text", async () => {
    expect(plainTitle("a\u202Eb\u0007c\u200Bd")).toBe("abcd");
    const markup = "<img src=x onerror=alert(1)>";
    run.mockImplementation((command: string) =>
      Promise.resolve(
        command === "instructions.list"
          ? { instructions: [instruction(3, markup, "proposed", 0)] }
          : {
              instruction: { ...instruction(3, markup, "proposed", 0), revision: 1 },
              proposals: [],
            },
      ),
    );
    await refreshWaiting(1);
    const view = render(() => (
      <ul>
        <WaitingInstructions />
      </ul>
    ));
    expect(view.container.querySelector("img")).toBeNull();
    expect(screen.getByText(markup)).toBeTruthy();
  });
});
