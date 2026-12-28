import { beforeEach, describe, expect, it, vi } from "vitest";
import { approveReview, rejectReview } from "../instructions/store";
import type { Review } from "../instructions/types";
import { DECISION } from "./consts";
import { decidedInstructions, resetDecided } from "./decided";

const run = vi.hoisted(() => vi.fn());
vi.mock("../../shared/api/commands", () => ({ runCommand: run }));

const REVIEW = {
  key: "1-7",
  title: "Naming rules",
  revision: 1,
  proposal: { id: 7 },
  instruction: { id: 1 },
} as unknown as Review;

describe("a decision of the person on a proposal", () => {
  beforeEach(() => {
    run.mockReset();
    run.mockResolvedValue({ instructions: [], instruction: {}, proposals: [] });
    resetDecided();
  });

  it("is followed by a read of what the server kept", async () => {
    run.mockImplementation((command: string) =>
      command === "instructions.decided"
        ? Promise.resolve({
            decisions: [{ title: "Naming rules", result: "approved", at: 5000 }],
          })
        : Promise.resolve({ instructions: [], instruction: {}, proposals: [] }),
    );
    await approveReview(1, REVIEW);
    await Promise.resolve();
    expect(run).toHaveBeenCalledWith("instructions.approve", expect.anything());
    expect(decidedInstructions(1).map((entry) => entry.result)).toEqual([DECISION.approved]);
  });

  it("does not note anything itself: the server does", async () => {
    run.mockRejectedValueOnce(new Error("refused"));
    await rejectReview(1, REVIEW);
    expect(decidedInstructions(1)).toHaveLength(0);
  });
});
