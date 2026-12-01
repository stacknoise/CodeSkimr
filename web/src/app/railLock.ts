import { projects, projectsScanning } from "../features/projects/projects";
import { t } from "../shared/i18n/i18n";
import { I18N_KEYS } from "../shared/i18n/keys";
import { activeProject } from "../shared/project/active";
import type { Route } from "./consts";

/** Why the button of `route` is shut because of a scan of the open project, or `undefined` if it
 * is not. The statistics are stored by whoever counts them first, so they wait for the end of
 * every scan; the screens that show scan data have nothing to show before the first scan of a
 * project has ended, but read the older scan while a later one runs. The notes, the conventions
 * (they read the project folder), the MCP log and the settings need no scan and stay open. */
export function scanLockReason(route: Route): string | undefined {
  const project = activeProject();
  if (route.scanLock === undefined || project === null) {
    return undefined;
  }
  const row = projects().find((entry) => entry.id === project);
  if (row?.running !== true && !projectsScanning().has(project)) {
    return undefined;
  }
  const key =
    route.scanLock === "any"
      ? I18N_KEYS.NAV_SCAN_LOCKED_ANY
      : row?.scan === null
        ? I18N_KEYS.NAV_SCAN_LOCKED_FIRST
        : undefined;
  return key === undefined ? undefined : t(key, { name: t(route.label) });
}
