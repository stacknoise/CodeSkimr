import { ESCAPE_KEY } from "../../shared/keys/consts";
import type { JSX } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { useKeydown } from "../../shared/keys/keydown";
import { useLayer } from "../../shared/keys/layers";
import { useDialogFocus } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";

import { Button, PrimaryButton } from "../../shared/ui/Button";
import { TRANSFER_TITLE_ID } from "./consts";
import shell from "./Conflict.module.css";
import styles from "./Transfer.module.css";

/** The frame of the dialogs of the import and the export: the title, the content and the buttons
 * at the bottom. Escape closes it, Tab stays inside and the focus goes to `first` when it opens
 * (and back to the button that opened it when it closes). */
export function TransferDialog(props: {
  title: string;
  onClose: () => void;
  first: () => HTMLElement | undefined;
  children: JSX.Element;
  actions: JSX.Element;
}) {
  let dialog: HTMLDivElement | undefined;
  useLayer(() => true);
  useKeydown((event) => {
    if (event.key === ESCAPE_KEY) {
      props.onClose();
    }
  });
  useDialogFocus(() => dialog, props.first);
  return (
    <Modal
      labelledBy={TRANSFER_TITLE_ID}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={shell.dialog ?? ""}
      scrimClass={shell.scrim ?? ""}
    >
      <h2 id={TRANSFER_TITLE_ID} class={shell.title}>
        {props.title}
      </h2>
      <div class={styles.body}>{props.children}</div>
      <div class={shell.actions}>{props.actions}</div>
    </Modal>
  );
}

/** The button that closes a dialog without doing anything. */
export function CloseButton(props: {
  label: string;
  onClick: () => void;
  ref?: (el: HTMLButtonElement) => void;
}) {
  return (
    <Button ref={props.ref} onClick={props.onClick}>
      {props.label}
    </Button>
  );
}

/** The note that a project from a Git address has no folder to read from or write to. */
export function NoFolder() {
  return (
    <p class={shell.note} role="note">
      {t(I18N_KEYS.INSTR_TRANSFER_NO_FOLDER)}
    </p>
  );
}

/** The buttons of a dialog that does one thing: cancel, and the main button with its text. */
export function SubmitActions(props: {
  submit: { label: string; disabled: boolean; run: () => void };
  onClose: () => void;
}) {
  return (
    <>
      <CloseButton label={t(I18N_KEYS.INSTR_TRANSFER_CANCEL)} onClick={props.onClose} />
      <PrimaryButton onClick={props.submit.run} disabled={props.submit.disabled}>
        {props.submit.label}
      </PrimaryButton>
    </>
  );
}
