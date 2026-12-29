import { describe, expect, it } from "vitest";
import { settledLimited } from "./limited";

describe("settledLimited", () => {
  it("never runs more calls at once than the limit, and keeps the order of the results", async () => {
    let running = 0;
    let most = 0;
    const results = await settledLimited([1, 2, 3, 4, 5, 6, 7], 3, async (item) => {
      running += 1;
      most = Math.max(most, running);
      await new Promise((done) => setTimeout(done, 1));
      running -= 1;
      return item * 2;
    });
    expect(most).toBe(3);
    expect(results.map((one) => (one.status === "fulfilled" ? one.value : null))).toEqual([
      2, 4, 6, 8, 10, 12, 14,
    ]);
  });

  it("reports a failed call at its place and goes on with the rest", async () => {
    const results = await settledLimited([1, 2, 3], 2, async (item) => {
      if (item === 2) {
        throw new Error("no");
      }
      return item;
    });
    expect(results.map((one) => one.status)).toEqual(["fulfilled", "rejected", "fulfilled"]);
  });

  it("treats a call that throws at once like a failed call", async () => {
    const results = await settledLimited([1, 2], 2, (item) => {
      if (item === 1) {
        throw new Error("at once");
      }
      return Promise.resolve(item);
    });
    expect(results.map((one) => one.status)).toEqual(["rejected", "fulfilled"]);
  });

  it("answers an empty list at once", async () => {
    expect(await settledLimited([], 3, async () => 1)).toEqual([]);
  });
});
