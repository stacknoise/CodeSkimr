import { createSignal, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { useKeydown } from "../../shared/keys/keydown";
import { useLayer } from "../../shared/keys/layers";
import { Button } from "../../shared/ui/Button";
import { useDialogFocus } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";
import { busyReason, scanOffReason } from "../projects/busy";
import type { ProjectRow } from "../projects/types";
import { CANCEL_KEY, SETTINGS_DIALOG_TITLE_ID } from "./consts";
import type { State } from "./Retention";
import { Retention } from "./Retention";
import styles from "./SettingsDialog.module.css";

/** The dialog with the settings of the scan tab: the number of last scans and of kept snapshots.
 * Esc closes it through the layer, so a question or menu above it takes the key first. */
function SettingsDialog(props: { row: ProjectRow; state: State; onClose: () => void }) {
  let dialog: HTMLDivElement | undefined;
  let close: HTMLButtonElement | undefined;
  useLayer(() => true);
  useKeydown((event) => {
    if (event.key === CANCEL_KEY) {
      props.onClose();
    }
  });
  useDialogFocus(
    () => dialog,
    () => close,
  );
  return (
    <Modal
      labelledBy={SETTINGS_DIALOG_TITLE_ID}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <div class={styles.head}>
        <h2 id={SETTINGS_DIALOG_TITLE_ID} class={styles.title}>
          {t(I18N_KEYS.SCAN_SETTINGS_TITLE)}
        </h2>
        <Button ref={(el) => (close = el)} onClick={props.onClose}>
          {t(I18N_KEYS.SCAN_SETTINGS_CLOSE)}
        </Button>
      </div>
      <Retention row={props.row} state={props.state} />
    </Modal>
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
