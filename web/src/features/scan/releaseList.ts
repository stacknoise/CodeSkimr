import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { RELEASE_ERROR, RELEASE_NAME_MAX, RELEASE_NOTE_MAX, SHORT_COMMIT_LENGTH } from "./consts";
import type { ReleaseEntry, SnapshotEntry } from "./types";

/** The releases, newest first: by the time of their scan, and for the same time by snapshot. */
export function releaseOrder(releases: readonly ReleaseEntry[]): ReleaseEntry[] {
  return [...releases].sort((a, b) => b.created - a.created || b.snapshot - a.snapshot);
}

/** The release before `release` in time, or `undefined` for the oldest one. */
export function releaseBefore(
  releases: readonly ReleaseEntry[],
  release: ReleaseEntry,
): ReleaseEntry | undefined {
  const ordered = releaseOrder(releases);
  return ordered[ordered.indexOf(release) + 1];
}

/** The scan that wrote a snapshot: the comparison names a snapshot by it. */
export function scanOf(snapshots: readonly SnapshotEntry[], snapshot: number): number | undefined {
  return snapshots.find((entry) => entry.snapshot === snapshot)?.scan;
}

/** The snapshots a release can be made of: those that are not a release yet. */
export function adoptable(
  snapshots: readonly SnapshotEntry[],
  releases: readonly ReleaseEntry[],
): SnapshotEntry[] {
  const named = new Set(releases.map((release) => release.snapshot));
  return snapshots.filter((entry) => !named.has(entry.snapshot));
}

/** The snapshot that a finished scan gives the name to: the newest one. A scan that changed
 * nothing confirms the newest snapshot instead of writing a new one, so the newest is right then
 * too, but only if the scan did not fail. */
export function snapshotToName(
  before: number | undefined,
  after: number | undefined,
  scanFailed: boolean,
): number | undefined {
  if (after === undefined) return undefined;
  return after !== before || !scanFailed ? after : undefined;
}

/** What stands in the field "Name" when a suggestion arrives: the suggestion (or nothing, if Git
 * has none), but never over what the user typed. */
export function prefilled(touched: boolean, typed: string, suggestion: string | null): string {
  return touched ? typed : (suggestion ?? "");
}

/** The first problem of a name and a note, as the error code the server answers with: `PRJ-130`
 * for an empty or long name or note or one over several lines, `PRJ-131` for a name that is taken.
 * `null` if both are fine. */
export function nameProblem(
  name: string,
  note: string,
  taken: readonly string[],
): ErrorCode | null {
  const oneLine = (text: string) => !/[\r\n]/.test(text);
  const trimmed = name.trim();
  const badName = trimmed === "" || trimmed.length > RELEASE_NAME_MAX || !oneLine(trimmed);
  const badNote = note.trim().length > RELEASE_NOTE_MAX || !oneLine(note.trim());
  if (badName || badNote) return RELEASE_ERROR.invalid;
  return taken.includes(trimmed) ? RELEASE_ERROR.taken : null;
}

/** Whether the typed text is the name of the release: the check before "Delete" is on. */
export function nameConfirmed(typed: string, release: ReleaseEntry): boolean {
  return typed === release.name;
}

/** The origin of a release: its tag with the short commit, the commit without a tag, or a dash. */
export function originText(release: ReleaseEntry, tag: string | null): string {
  const commit = release.commit?.slice(0, SHORT_COMMIT_LENGTH);
  if (commit === undefined) return t(I18N_KEYS.SCAN_UNAVAILABLE);
  return tag === null
    ? t(I18N_KEYS.RELEASE_ORIGIN_NO_TAG, { commit })
    : t(I18N_KEYS.RELEASE_ORIGIN_TAG, { tag, commit });
}
