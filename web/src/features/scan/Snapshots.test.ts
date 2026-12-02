import { describe, expect, it } from "vitest";
import { keptTicks } from "./Snapshots";
import type { SnapshotEntry } from "./types";

const entry = (snapshot: number) => ({ snapshot }) as SnapshotEntry;

describe("the ticks of the list of snapshots", () => {
  it("drops the tick of a snapshot that a scan has deleted", () => {
    expect(keptTicks([3, 5], [entry(5), entry(4)])).toEqual([5]);
  });

  it("keeps the ticks while all snapshots are there", () => {
    expect(keptTicks([4, 5], [entry(5), entry(4)])).toEqual([4, 5]);
  });
});
