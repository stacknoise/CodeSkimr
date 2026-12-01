import { createSignal, Show } from "solid-js";
import { errorText, t } from "../../shared/i18n/i18n";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Modal } from "../../shared/ui/Modal";
import { useDialogFocus } from "../../shared/ui/dialogFocus";
import { useKeydown } from "../../shared/keys/keydown";
import { useLayer } from "../../shared/keys/layers";
import { BASELINE_DIALOG_TITLE_ID, CLOSE_KEY } from "./consts";
import {
  baselineWriteFailure,
  clearBaselineFailure,
  droppedEntries,
  newTotal,
  setShowKnown,
  writeBaseline,
} from "./conventions";
import type { ConventionsOut } from "./types";
import styles from "./RuleLimitDialog.module.css";

/** The three counts of what writing does: new findings come in, paid entries drop out, the rest
 * stays. */
function Counts(props: { answer: ConventionsOut }) {
  return (
    <ul class={styles.explain}>
      <li>{t(I18N_KEYS.CONVENTIONS_BASELINE_ADDED, { count: newTotal(props.answer) })}</li>
      <li>{t(I18N_KEYS.CONVENTIONS_BASELINE_DROPPED, { count: droppedEntries(props.answer) })}</li>
      <li>{t(I18N_KEYS.CONVENTIONS_BASELINE_STAYS, { count: props.answer.known })}</li>
    </ul>
  );
}

/** Why writing failed: the text of its code, or a general sentence without one. */
function WriteFailed() {
  return (
    <Show when={baselineWriteFailure()}>
      {(failure) => (
        <p class={styles.error} role="alert">
          {failure().code === null
            ? t(I18N_KEYS.CONVENTIONS_BASELINE_FAILED)
            : errorText(failure().code as ErrorCode)}
        </p>
      )}
    </Show>
  );
}

/** What writing does, from the counts of the last check, and why it may fail. */
function Body(props: { answer: ConventionsOut }) {
  return (
    <div class={styles.body}>
      <p class={styles.explain}>{t(I18N_KEYS.CONVENTIONS_BASELINE_EXPLAIN)}</p>
      <Counts answer={props.answer} />
      <Show when={newTotal(props.answer) > 0}>
        <p class={styles.preview} role="status">
          {t(I18N_KEYS.CONVENTIONS_BASELINE_WARN)}
        </p>
      </Show>
      <WriteFailed />
    </div>
  );
}

/** The buttons of the dialog: leave, look at the new findings first, write. */
function Foot(props: {
  busy: boolean;
  onClose: () => void;
  onLook: () => void;
  onWrite: () => void;
}) {
  return (
    <div class={styles.foot}>
      <button type="button" class={styles.secondary} onClick={props.onClose}>
        {t(I18N_KEYS.CONVENTIONS_BASELINE_CANCEL)}
      </button>
      <button type="button" class={styles.secondary} onClick={props.onLook}>
        {t(I18N_KEYS.CONVENTIONS_BASELINE_LOOK)}
      </button>
      <button type="button" class={styles.primary} disabled={props.busy} onClick={props.onWrite}>
        {t(
          props.busy
            ? I18N_KEYS.CONVENTIONS_BASELINE_WRITING
            : I18N_KEYS.CONVENTIONS_BASELINE_WRITE,
        )}
      </button>
    </div>
  );
}

/** The dialog "Update baseline" (mock 56, variant A, ADR 0142): what writing the file does, from
 * the counts of the last check, and the way to look at the new findings first. */
export function BaselineDialog(props: {
  project: number;
  answer: ConventionsOut;
  onClose: () => void;
}) {
  let dialog: HTMLDivElement | undefined;
  const [busy, setBusy] = createSignal(false);
  useLayer(() => true);
  useKeydown((event) => event.key === CLOSE_KEY && props.onClose());
  useDialogFocus(() => dialog);
  clearBaselineFailure();
  const write = async () => {
    setBusy(true);
    const done = await writeBaseline(props.project);
    setBusy(false);
    if (done) props.onClose();
  };
  const look = () => {
    setShowKnown(false);
    props.onClose();
  };
  return (
    <Modal
      labelledBy={BASELINE_DIALOG_TITLE_ID}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <h2 id={BASELINE_DIALOG_TITLE_ID} class={styles.title}>
        {t(I18N_KEYS.CONVENTIONS_BASELINE_TITLE)}
      </h2>
      <Body answer={props.answer} />
      <Foot busy={busy()} onClose={props.onClose} onLook={look} onWrite={() => void write()} />
    </Modal>
  );
}
