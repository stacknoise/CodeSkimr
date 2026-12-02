import { For } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { useKeydown } from "../../shared/keys/keydown";
import { useLayer } from "../../shared/keys/layers";
import { cx } from "../../shared/ui/cx";
import { useDialogFocus } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";
import { CANCEL_KEY } from "../scan/consts";
import { CONFLICT_TITLE_ID } from "./consts";
import { markLines } from "./diff";
import { Author } from "./Marks";
import type { Conflict } from "./types";
import styles from "./Conflict.module.css";

/** One version of the text, line by line; a line that the other version lacks is marked. */
function Version(props: { label: string; text: string; other: string }) {
  return (
    <section class={styles.version}>
      <h3>{props.label}</h3>
      <pre class={styles.lines}>
        <For each={markLines(props.text, props.other)}>
          {(line) => <span class={cx(line.changed && styles.changed)}>{line.text}</span>}
        </For>
      </pre>
    </section>
  );
}

/** The two versions side by side. */
function Versions(props: { conflict: Conflict }) {
  const name = () => props.conflict.theirs.author_name;
  const theirs = () => props.conflict.theirs.text ?? "";
  return (
    <div class={styles.versions}>
      <Version
        label={t(I18N_KEYS.INSTR_CONFLICT_MINE)}
        text={props.conflict.mine.text}
        other={theirs()}
      />
      <Version
        label={t(I18N_KEYS.INSTR_CONFLICT_THEIRS, { name: name() })}
        text={theirs()}
        other={props.conflict.mine.text}
      />
    </div>
  );
}

/** The buttons of the decision. Merging line by line is not there yet: it is off and says so. */
function Decisions(props: {
  busy: boolean;
  cancelRef: (el: HTMLButtonElement) => void;
  onCancel: () => void;
  onTake: () => void;
  onKeep: () => void;
}) {
  return (
    <div class={styles.actions}>
      <button type="button" ref={props.cancelRef} class={styles.secondary} onClick={props.onCancel}>
        {t(I18N_KEYS.INSTR_CONFLICT_CANCEL)}
      </button>
      <button type="button" class={styles.secondary} disabled={props.busy} onClick={props.onTake}>
        {t(I18N_KEYS.INSTR_CONFLICT_TAKE)}
      </button>
      <button type="button" class={styles.secondary} disabled={props.busy} onClick={props.onKeep}>
        {t(I18N_KEYS.INSTR_CONFLICT_KEEP)}
      </button>
      <button
        type="button"
        class={styles.primary}
        disabled
        title={t(I18N_KEYS.INSTR_CONFLICT_MERGE_HINT)}
      >
        {t(I18N_KEYS.INSTR_CONFLICT_MERGE)}
      </button>
    </div>
  );
}

/** The head of the dialog: what happened and who saved meanwhile. */
function Intro(props: { conflict: Conflict }) {
  return (
    <>
      <h2 id={CONFLICT_TITLE_ID} class={styles.title}>
        {t(I18N_KEYS.INSTR_CONFLICT_TITLE)}
      </h2>
      <p class={styles.text}>
        {t(I18N_KEYS.INSTR_CONFLICT_TEXT, {
          mine: props.conflict.mineRevision,
          theirs: props.conflict.theirs.revision,
          name: props.conflict.theirs.author_name,
        })}
      </p>
      <p class={styles.who}>
        <Author row={props.conflict.theirs} />
      </p>
    </>
  );
}

/** The dialog of a save against a changed revision (mock 57 b). Both versions stay on the screen
 * and nothing is saved until the person decides: cancel (back to the editor), take the other
 * version, or save the own one over it. */
export function ConflictDialog(props: {
  conflict: Conflict;
  busy: boolean;
  onCancel: () => void;
  onTake: () => void;
  onKeep: () => void;
}) {
  let dialog: HTMLDivElement | undefined;
  let cancel: HTMLButtonElement | undefined;
  useLayer(() => true);
  useKeydown((event) => {
    if (event.key === CANCEL_KEY) {
      props.onCancel();
    }
  });
  useDialogFocus(
    () => dialog,
    () => cancel,
  );
  return (
    <Modal
      labelledBy={CONFLICT_TITLE_ID}
      onClose={props.onCancel}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <Intro conflict={props.conflict} />
      <Versions conflict={props.conflict} />
      <p class={styles.note}>{t(I18N_KEYS.INSTR_CONFLICT_NOTE)}</p>
      <Decisions
        busy={props.busy}
        cancelRef={(el) => (cancel = el)}
        onCancel={props.onCancel}
        onTake={props.onTake}
        onKeep={props.onKeep}
      />
    </Modal>
  );
}
