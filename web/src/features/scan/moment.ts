import { currentLanguage } from "../../shared/i18n/i18n";
import { HISTORY_MOMENT, MS_PER_SECOND, SNAPSHOT_COUNTER_SPAN } from "./consts";

/** The day and the time of a scan, in the language of the screen. `created` is in seconds since
 * 1970. */
export function moment(created: number): string {
  return new Date(created * MS_PER_SECOND).toLocaleString(currentLanguage(), HISTORY_MOMENT);
}

/** The number of a snapshot within its project, as the screen names it: the id of a snapshot
 * carries the project number in its high bits (ADR 0095). */
export function snapshotNumber(snapshot: number): number {
  return snapshot % SNAPSHOT_COUNTER_SPAN;
}
