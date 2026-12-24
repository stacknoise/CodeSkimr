import type { JSX } from "solid-js";
import { useDialog } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";
import styles from "./ReleaseDialog.module.css";

/** The frame that both release dialogs share: the layer, Esc to close, the focus on the field
 * that `children` hands out through `first`, and the box with its scrim. */
export function ReleaseModal(props: {
  titleId: string;
  onClose: () => void;
  children: (first: (el: HTMLInputElement) => void) => JSX.Element;
}) {
  let dialog: HTMLDivElement | undefined;
  let field: HTMLInputElement | undefined;
  useDialog(
    props.onClose,
    () => dialog,
    () => field,
  );
  return (
    <Modal
      labelledBy={props.titleId}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      {props.children((el) => (field = el))}
    </Modal>
  );
}
