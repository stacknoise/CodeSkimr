import { createRoot, createSignal } from "solid-js";
import { describe, expect, it, vi } from "vitest";
import { bindSortToAddress } from "./addressSort";
import type { SortState } from "./sort";

const BY_NAME: SortState = { column: "name", direction: "ascending" };
const BY_SIZE: SortState = { column: "size", direction: "descending" };

describe("a sort in a module signal bound to the address (ADR 0157)", () => {
  it("starts with the sort of the address, whatever the signal held", () => {
    window.history.replaceState(null, "", "/x?sort.t=size.descending");
    createRoot((dispose) => {
      const [sort, setSort] = createSignal<SortState | null>(BY_NAME);
      bindSortToAddress("t", sort, setSort);
      expect(sort()).toEqual(BY_SIZE);
      dispose();
    });
  });

  it("starts with the default when the address says nothing", () => {
    window.history.replaceState(null, "", "/x");
    createRoot((dispose) => {
      const [sort, setSort] = createSignal<SortState | null>(BY_SIZE);
      bindSortToAddress("t", sort, setSort, BY_NAME);
      expect(sort()).toEqual(BY_NAME);
      dispose();
    });
  });

  it("writes a change, leaves the default out and marks a cleared sort", async () => {
    window.history.replaceState(null, "", "/x?a=1");
    const [sort, setSort] = createSignal<SortState | null>(null);
    const dispose = createRoot((stop) => {
      bindSortToAddress("t", sort, setSort, BY_NAME);
      return stop;
    });
    await vi.waitFor(() => expect(window.location.search).toBe("?a=1"));
    setSort(BY_SIZE);
    await vi.waitFor(() => expect(window.location.search).toBe("?a=1&sort.t=size.descending"));
    setSort(null);
    await vi.waitFor(() => expect(window.location.search).toBe("?a=1&sort.t=none"));
    dispose();
  });
});
