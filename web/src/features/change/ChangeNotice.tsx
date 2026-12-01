import { Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { projectBusy } from "../projects/busy";
import { projects, rescanProject } from "../projects/projects";
import { runsElsewhere } from "../scan/jobs";
import { elsewhereText } from "../scan/jobsView";
import { NAMING_RULES_DIFFER } from "./consts";
import styles from "./ChangeScreen.module.css";

/** Why the full scan cannot start now, `undefined` when it can: another scan of the project runs. */
function reasonOff(project: number): string | undefined {
  const origin = projects().find((row) => row.id === project)?.running_in;
  if (runsElsewhere(origin)) {
    return elsewhereText(I18N_KEYS.SCAN_EXTERNAL_REASON, origin);
  }
  return projectBusy(project) ? t(I18N_KEYS.SCAN_BUSY_REASON) : undefined;
}

/** The button that scans the open project fully; greyed out with the reason while a scan runs. */
function FullScan(props: { project: number }) {
  return (
    <button
      type="button"
      class={styles.copy}
      disabled={reasonOff(props.project) !== undefined}
      title={reasonOff(props.project) ?? t(I18N_KEYS.CHANGE_VIEW_FULL_SCAN_HINT)}
      onClick={() => void rescanProject(props.project, true, true)}
    >
      {t(I18N_KEYS.CHANGE_VIEW_FULL_SCAN)}
    </button>
  );
}

/** The note about a failed read. When the scans used different naming rules (`CMP-301`), it also
 * offers the full scan that cures it. */
export function ChangeNotice(props: {
  text: string;
  code: ErrorCode | null;
  class?: string | undefined;
}) {
  return (
    <NoticeBox class={props.class} alert text={props.text} code={props.code}>
      <Show when={props.code === NAMING_RULES_DIFFER ? activeProject() : null}>
        {(project) => <FullScan project={project()} />}
      </Show>
    </NoticeBox>
  );
}
