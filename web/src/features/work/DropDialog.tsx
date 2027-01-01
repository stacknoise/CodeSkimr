import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, DangerFilledButton } from "../../shared/ui/Button";
import { useDialog } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";
import { DROP_DIALOG_TITLE_ID } from "./consts";
import styles from "./DropDialog.module.css";

/** The question before a work is dropped: the drop ends the work and CodeSkimr never follows that
 * branch again, so it is asked first. The focus starts on "Cancel", a stray Enter drops nothing. */
export function DropDialog(props: { name: string; onYes: () => void; onNo: () => void }) {
  let dialog: HTMLDivElement | undefined;
  let cancel: HTMLButtonElement | undefined;
  useDialog(
    props.onNo,
    () => dialog,
    () => cancel,
  );
  return (
    <Modal
      labelledBy={DROP_DIALOG_TITLE_ID}
      onClose={props.onNo}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <h2 id={DROP_DIALOG_TITLE_ID} class={styles.title}>
        {t(I18N_KEYS.WORK_DROP_TITLE, { name: props.name })}
      </h2>
      <p class={styles.note}>{t(I18N_KEYS.WORK_DROP_NOTE)}</p>
      <div class={styles.foot}>
        <Button ref={(el) => (cancel = el)} onClick={props.onNo}>
          {t(I18N_KEYS.WORK_DROP_CANCEL)}
        </Button>
        <DangerFilledButton onClick={props.onYes}>
          {t(I18N_KEYS.WORK_DROP_CONFIRM)}
        </DangerFilledButton>
      </div>
    </Modal>
  );
}
