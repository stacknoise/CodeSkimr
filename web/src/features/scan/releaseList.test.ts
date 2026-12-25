import { describe, expect, it } from "vitest";
import { setLanguage } from "../../shared/i18n/i18n";
import {
  adoptable,
  nameConfirmed,
  nameProblem,
  originText,
  prefilled,
  releaseBefore,
  releaseOrder,
  scanOf,
  snapshotToName,
} from "./releaseList";
import type { ReleaseEntry, SnapshotEntry } from "./types";

const release = (snapshot: number, created: number, name = `v${snapshot}`) =>
  ({ snapshot, created, name, commit: "6b97a1a1234", note: null }) as ReleaseEntry;
const snapshot = (id: number, scan = id) => ({ snapshot: id, scan }) as SnapshotEntry;

describe("the order of the releases", () => {
  it("puts the newest first and breaks a tie by the snapshot", () => {
    const ordered = releaseOrder([release(1, 10), release(3, 30), release(2, 30)]);
    expect(ordered.map((entry) => entry.snapshot)).toEqual([3, 2, 1]);
  });

  it("names the release before another one, and none before the oldest", () => {
    const all = [release(1, 10), release(2, 20), release(3, 30)];
    expect(releaseBefore(all, all[2] as ReleaseEntry)?.snapshot).toBe(2);
    expect(releaseBefore(all, all[0] as ReleaseEntry)).toBeUndefined();
  });
});

describe("the snapshots of a release", () => {
  it("finds the scan that wrote a snapshot", () => {
    expect(scanOf([snapshot(4, 7)], 4)).toBe(7);
    expect(scanOf([snapshot(4, 7)], 5)).toBeUndefined();
  });

  it("offers only snapshots that are not a release yet", () => {
    const offered = adoptable([snapshot(1), snapshot(2)], [release(2, 20)]);
    expect(offered.map((entry) => entry.snapshot)).toEqual([1]);
  });
});

describe("the snapshot that a finished scan gives the name to", () => {
  it("takes the newest snapshot when the scan wrote a new one", () => {
    expect(snapshotToName(4, 5, false)).toBe(5);
    expect(snapshotToName(undefined, 5, false)).toBe(5);
  });

  it("takes the newest one when the scan changed nothing and confirmed it", () => {
    expect(snapshotToName(5, 5, false)).toBe(5);
  });

  it("takes none when the scan failed without writing a snapshot, or nothing is stored", () => {
    expect(snapshotToName(5, 5, true)).toBeUndefined();
    expect(snapshotToName(undefined, undefined, false)).toBeUndefined();
  });
});

describe("the name suggestion", () => {
  it("fills the field with the suggestion while the user has not typed", () => {
    expect(prefilled(false, "", "v2.4.0")).toBe("v2.4.0");
    expect(prefilled(false, "v2.3.0", "v2.4.0")).toBe("v2.4.0");
  });

  it("leaves the field empty without a suggestion", () => {
    expect(prefilled(false, "", null)).toBe("");
  });

  it("never replaces what the user typed", () => {
    expect(prefilled(true, "mine", "v2.4.0")).toBe("mine");
  });
});

describe("the check of a name before a scan starts", () => {
  it("answers PRJ-130 for an empty, long or multi-line name or note", () => {
    expect(nameProblem("  ", "", [])).toBe("PRJ-130");
    expect(nameProblem("a".repeat(65), "", [])).toBe("PRJ-130");
    expect(nameProblem("v1", "x".repeat(201), [])).toBe("PRJ-130");
    expect(nameProblem("v1\nv2", "", [])).toBe("PRJ-130");
  });

  it("answers PRJ-131 for a name that another snapshot has", () => {
    expect(nameProblem(" v2.3.0 ", "", ["v2.3.0"])).toBe("PRJ-131");
  });

  it("accepts a name of 64 characters and a note", () => {
    expect(nameProblem("a".repeat(64), "Christmas release", ["v2.3.0"])).toBeNull();
  });
});

describe("the confirmation of a delete", () => {
  it("is on only for the exact name", () => {
    expect(nameConfirmed("v2.3.0", release(1, 1, "v2.3.0"))).toBe(true);
    expect(nameConfirmed("v2.3", release(1, 1, "v2.3.0"))).toBe(false);
    expect(nameConfirmed("V2.3.0", release(1, 1, "v2.3.0"))).toBe(false);
  });
});

describe("the origin of a release", () => {
  it("shows the tag with the short commit, the commit alone, or a dash", () => {
    setLanguage("en");
    expect(originText(release(1, 1), "v2.3.0")).toBe("Tag v2.3.0 · 6b97a1a");
    expect(originText(release(1, 1), null)).toBe("6b97a1a · without Git tag");
    expect(originText({ ...release(1, 1), commit: null }, null)).toBe("—");
  });
});
