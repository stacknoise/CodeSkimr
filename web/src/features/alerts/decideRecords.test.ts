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

  it("is noted with its result once the server took it", async () => {
    await approveReview(1, REVIEW);
    await rejectReview(1, REVIEW);
    expect(decidedInstructions(1).map((entry) => entry.result)).toEqual([
      DECISION.rejected,
      DECISION.approved,
    ]);
  });

  it("is not noted when the server refused it", async () => {
    run.mockRejectedValueOnce(new Error("refused"));
    await approveReview(1, REVIEW);
    expect(decidedInstructions(1)).toHaveLength(0);
  });
});
