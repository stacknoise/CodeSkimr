import { RELEASE_FLAG, RELEASE_FLAG_GAP } from "../scan/consts";
import type { ReleaseEntry, SnapshotEntry } from "../scan/types";
import { changeReleases, changeScans } from "./change";

/** The release a snapshot is, `undefined` for an ordinary snapshot (ADR 0290). */
export function releaseOf(entry: SnapshotEntry): ReleaseEntry | undefined {
  return changeReleases().find((release) => release.snapshot === entry.snapshot);
}

/** The name of a release with its flag. */
export function flagged(name: string): string {
  return `${RELEASE_FLAG}${RELEASE_FLAG_GAP}${name}`;
}

/** Splits indexes into the list of the scans (newest first) into those of releases and those of
 * ordinary snapshots; a release is only in the first group. Without a release the second group
 * holds everything, so the selector needs no groups. */
export function grouped(indexes: readonly number[]): { releases: number[]; snapshots: number[] } {
  const scans = changeScans()?.snapshots ?? [];
  const isRelease = (index: number) => {
    const entry = scans[index];
    return entry !== undefined && releaseOf(entry) !== undefined;
  };
  return {
    releases: indexes.filter(isRelease),
    snapshots: indexes.filter((index) => !isRelease(index)),
  };
}
