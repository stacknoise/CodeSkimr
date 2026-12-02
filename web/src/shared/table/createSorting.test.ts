import { createRoot } from "solid-js";
import { describe, expect, it, vi } from "vitest";
import { createSorting } from "./createSorting";

const value = (row: { n: number }) => row.n;

describe("the sort of a table in the address (ADR 0157)", () => {
  it("starts with the sort of the address and writes a change back", async () => {
    window.history.replaceState(null, "", "/codes?sort=n~descending");
    const dispose = createRoot((stop) => {
      const order = createSorting(() => [{ n: 1 }, { n: 3 }, { n: 2 }], value, "sort");
      expect(order.sorted().map((row) => row.n)).toEqual([3, 2, 1]);
      order.setSort({ column: "n", direction: "ascending" });
      return stop;
    });
    await vi.waitFor(() => expect(window.location.search).toBe("?sort=n%7Eascending"));
    dispose();
  });

  it("leaves the address alone without a key", () => {
    window.history.replaceState(null, "", "/codes?x=1");
    createRoot((dispose) => {
      createSorting(() => [], value).setSort({ column: "n", direction: "ascending" });
      expect(window.location.search).toBe("?x=1");
      dispose();
    });
  });
});
