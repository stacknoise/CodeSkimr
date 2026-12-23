import { createSignal } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, DangerFilledButton } from "../../shared/ui/Button";
import { useDialog } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";
import { EDITOR_REVOKE_TITLE_ID } from "./consts";
import { revokeEditor, type EditorRow } from "./editors";
import styles from "./RevokeDialog.module.css";

/** The heading and the sentence of the question. */
function Body(props: { row: EditorRow }) {
  return (
    <div class={styles.body}>
      <h2 id={EDITOR_REVOKE_TITLE_ID} class={styles.title}>
        {t(I18N_KEYS.SETTINGS_EDITORS_REVOKE_TITLE)}
      </h2>
      <p class={styles.text}>
        {t(I18N_KEYS.SETTINGS_EDITORS_REVOKE_TEXT, { name: props.row.name, host: props.row.host })}
      </p>
    </div>
  );
}

/** The question before an editor loses its key: the focus starts on "Cancel", so a stray Enter
 * disconnects nothing; Esc closes it. */
export function RevokeDialog(props: {
  row: EditorRow;
  onClose: () => void;
  onFailure: (error: unknown) => void;
}) {
  let dialog: HTMLDivElement | undefined;
  let cancel: HTMLButtonElement | undefined;
  const [busy, setBusy] = createSignal(false);
  useDialog(
    props.onClose,
    () => dialog,
    () => cancel,
  );
  const confirm = () => {
    setBusy(true);
    void revokeEditor(props.row.id).catch(props.onFailure).finally(props.onClose);
  };
  return (
    <Modal
      labelledBy={EDITOR_REVOKE_TITLE_ID}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <Body row={props.row} />
      <div class={styles.foot}>
        <Button ref={(el) => (cancel = el)} onClick={props.onClose}>
          {t(I18N_KEYS.SETTINGS_EDITORS_REVOKE_CANCEL)}
        </Button>
        <DangerFilledButton disabled={busy()} onClick={confirm}>
          {t(I18N_KEYS.SETTINGS_EDITORS_REVOKE)}
        </DangerFilledButton>
      </div>
    </Modal>
  );
}
