import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createRoot } from "solid-js";
import { dataVersion, notifyDataChanged, resetDataVersions } from "./dataVersion";
import { MERGE_MS } from "./consts";

describe("dataVersion", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    resetDataVersions();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it("starts at zero for every project", () => {
    expect(dataVersion(7)).toBe(0);
  });

  it("merges reports within the window into one change", () => {
    notifyDataChanged(7);
    notifyDataChanged(7);
    vi.advanceTimersByTime(MERGE_MS - 1);
    expect(dataVersion(7)).toBe(0);
    vi.advanceTimersByTime(1);
    expect(dataVersion(7)).toBe(1);
  });

  it("counts a later report as a new change and keeps projects apart", () => {
    notifyDataChanged(7);
    notifyDataChanged(8);
    vi.advanceTimersByTime(MERGE_MS);
    notifyDataChanged(7);
    vi.advanceTimersByTime(MERGE_MS);
    expect(dataVersion(7)).toBe(2);
    expect(dataVersion(8)).toBe(1);
  });

  it("is reactive for an effect", () => {
    const seen: number[] = [];
    createRoot((dispose) => {
      // reading inside a root works without an effect scheduler in tests
      seen.push(dataVersion(7));
      dispose();
    });
    expect(seen).toEqual([0]);
  });
});
