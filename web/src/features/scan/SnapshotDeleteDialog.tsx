import { Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, DangerFilledButton } from "../../shared/ui/Button";
import { useDialog } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import type { Failure } from "../explorer/failure";
import { SNAPSHOT_DELETE_TITLE_ID } from "./consts";
import styles from "./SnapshotDeleteDialog.module.css";

/** The text of a failed delete: the registered code, else a general one. */
function deleteFailureText(code: ErrorCode | null): string {
  if (code === null) return t(I18N_KEYS.SCAN_SNAPSHOTS_DELETE_FAILED);
  return errorText(code);
}

/** The heading, the sentence of the question and, after a failed call, what went wrong. */
function Body(props: { count: number; failure: Failure | null }) {
  return (
    <div class={styles.body}>
      <h2 id={SNAPSHOT_DELETE_TITLE_ID} class={styles.title}>
        {t(I18N_KEYS.SCAN_SNAPSHOTS_DELETE_ASK_TITLE)}
      </h2>
      <p class={styles.text}>{t(I18N_KEYS.SCAN_SNAPSHOTS_DELETE_ASK, { count: props.count })}</p>
      <Show when={props.failure}>
        {(problem) => (
          <NoticeBox alert text={deleteFailureText(problem().code)} code={problem().code} />
        )}
      </Show>
    </div>
  );
}

/** The question before snapshots are deleted for good (ADR 0272): the focus starts on "Cancel", so
 * a stray Enter deletes nothing; Esc closes it. The failure of the call shows inside the dialog. */
export function SnapshotDeleteDialog(props: {
  count: number;
  busy: boolean;
  failure: Failure | null;
  onConfirm: () => void;
  onClose: () => void;
}) {
  let dialog: HTMLDivElement | undefined;
  let cancel: HTMLButtonElement | undefined;
  useDialog(
    props.onClose,
    () => dialog,
    () => cancel,
  );
  return (
    <Modal
      labelledBy={SNAPSHOT_DELETE_TITLE_ID}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <Body count={props.count} failure={props.failure} />
      <div class={styles.foot}>
        <Button ref={(el) => (cancel = el)} onClick={props.onClose}>
          {t(I18N_KEYS.SCAN_SNAPSHOTS_DELETE_CANCEL)}
        </Button>
        <DangerFilledButton disabled={props.busy} onClick={props.onConfirm}>
          {t(I18N_KEYS.SCAN_SNAPSHOTS_DELETE_CONFIRM)}
        </DangerFilledButton>
      </div>
    </Modal>
  );
}
