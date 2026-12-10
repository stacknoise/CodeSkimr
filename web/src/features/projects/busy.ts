import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { runsElsewhere } from "../scan/jobs";
import { elsewhereText } from "../scan/jobsView";
import { projects, projectsScanning } from "./projects";

/** Whether a scan of the project runs, in this tab or in another program (console, watch mode,
 * agent). While it runs, it holds the write lock of the project's database: what writes there or
 * has to count first would collide with it (`STO-302`). */
export function projectBusy(project: number | null): boolean {
  if (project === null) {
    return false;
  }
  const row = projects().find((entry) => entry.id === project);
  return row?.running === true || projectsScanning().has(project);
}

/** The tooltip of a function that is off while a scan of the project runs; `undefined` if none
 * runs, so that the attribute is left out. */
export function busyReason(project: number | null): string | undefined {
  return projectBusy(project) ? t(I18N_KEYS.SCAN_BUSY_REASON) : undefined;
}

/** The attributes of a button that is off while a scan of the project runs, with the reason as its
 * tooltip. Spread into the button: `<button {...whileScanning(() => id)}>`. */
export function whileScanning(project: () => number | null): {
  readonly disabled: boolean;
  readonly title: string | undefined;
} {
  return {
    get disabled() {
      return projectBusy(project());
    },
    get title() {
      return busyReason(project());
    },
  };
}

/** Why a scan cannot start now, as the tooltip of its button: a scan of another program names
 * itself as the reason, else `usual` (a function that is not available is shown greyed out with
 * the reason). */
export function scanOffReason(
  origin: string | null | undefined,
  usual?: string,
): string | undefined {
  return runsElsewhere(origin) ? elsewhereText(I18N_KEYS.SCAN_EXTERNAL_REASON, origin) : usual;
}
