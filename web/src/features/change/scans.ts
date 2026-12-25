import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { SCAN_MODE } from "../projects/consts";
import { moment } from "../scan/moment";
import type { SnapshotEntry } from "../scan/types";
import { flagged, releaseOf } from "./releaseChoice";
import { PART_SEPARATOR, SHORT_COMMIT } from "./consts";

/** The first characters of the commit of a snapshot, `null` for one of a folder. */
function shortCommit(scan: SnapshotEntry): string | null {
  return scan.commit === null ? null : scan.commit.slice(0, SHORT_COMMIT);
}

/** The first part of a choice: the flag and name of a release with its time, else the snapshot
 * with its time. */
function snapshotText(scan: SnapshotEntry, newest: boolean): string {
  const release = releaseOf(scan);
  if (release) {
    return [flagged(release.name), moment(scan.created)].join(PART_SEPARATOR);
  }
  return newest
    ? t(I18N_KEYS.CHANGE_VIEW_SCAN_CURRENT, { time: moment(scan.created) })
    : t(I18N_KEYS.CHANGE_VIEW_SCAN_OPTION, { time: moment(scan.created) });
}

/** The snapshot as the choice of a selector names it: "Snapshot of <time> · full · commit"; the
 * newest one is "Current snapshot (<time>)": it is always the newest, so it is not offered a
 * second time with a date. */
export function optionText(scan: SnapshotEntry, newest: boolean): string {
  const mode = t(
    scan.mode === SCAN_MODE.incremental
      ? I18N_KEYS.SCAN_MODE_INCREMENTAL
      : I18N_KEYS.SCAN_MODE_FULL,
  );
  const commit = shortCommit(scan);
  const first = snapshotText(scan, newest);
  return [first, mode, ...(commit === null ? [] : [commit])].join(PART_SEPARATOR);
}
