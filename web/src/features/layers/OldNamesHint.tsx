import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { PrimaryButton } from "../../shared/ui/Button";
import { projects, rescanProject } from "../projects/projects";
import { SCAN_ADVICE_FULL } from "./consts";
import styles from "./LayersScreen.module.css";

/** The note that the names of the newest scan come from other naming rules than this program has,
 * with the button that starts the full scan that names everything anew. It stands where the
 * layers show: the explorer and the editor of the layers. Nothing shows while a scan runs, since
 * that scan may be the one that is asked for. */
export function OldNamesHint(props: { project: number }) {
  const row = () => projects().find((candidate) => candidate.id === props.project);
  return (
    <Show when={row()?.scan_advice === SCAN_ADVICE_FULL && !row()?.running && !row()?.removing}>
      <div class={styles.hint} role="note">
        <strong>{t(I18N_KEYS.LAYERS_OLD_NAMES_TITLE)}</strong>
        <span>{t(I18N_KEYS.LAYERS_OLD_NAMES_TEXT)}</span>
        <PrimaryButton onClick={() => void rescanProject(props.project, true, true)}>
          {t(I18N_KEYS.LAYERS_OLD_NAMES_ACTION)}
        </PrimaryButton>
      </div>
    </Show>
  );
}
