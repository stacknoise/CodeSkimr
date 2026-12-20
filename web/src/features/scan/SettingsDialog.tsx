import { createSignal, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { busyReason, scanOffReason } from "../projects/busy";
import type { ProjectRow } from "../projects/types";
import { SETTINGS_DIALOG_TITLE_ID } from "./consts";
import { ScanDialog } from "./ScanDialog";
import type { State } from "./Retention";
import { Retention } from "./Retention";
import styles from "./SettingsDialog.module.css";

/** The dialog with the settings of the scan tab: the number of last scans and of kept snapshots. */
function SettingsDialog(props: { row: ProjectRow; state: State; onClose: () => void }) {
  return (
    <ScanDialog
      titleId={SETTINGS_DIALOG_TITLE_ID}
      title={t(I18N_KEYS.SCAN_SETTINGS_TITLE)}
      closeLabel={t(I18N_KEYS.SCAN_SETTINGS_CLOSE)}
      onClose={props.onClose}
      classes={styles}
    >
      <Retention row={props.row} state={props.state} />
    </ScanDialog>
  );
}

/** The button "Settings" next to "New scan" and the dialog it opens. While a scan runs here or in
 * another program the button stays, switched off, with the reason as its tooltip. */
export function SettingsButton(props: { row: ProjectRow; state: State }) {
  const [open, setOpen] = createSignal(false);
  const reason = () => scanOffReason(props.row.running_in, busyReason(props.row.id));
  return (
    <span class={styles.host}>
      <Button disabled={reason() !== undefined} title={reason()} onClick={() => setOpen(true)}>
        {t(I18N_KEYS.SCAN_SETTINGS)}
      </Button>
      <Show when={open()}>
        <SettingsDialog row={props.row} state={props.state} onClose={() => setOpen(false)} />
      </Show>
    </span>
  );
}
