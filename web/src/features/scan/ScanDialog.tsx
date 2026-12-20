import type { JSX } from "solid-js";
import { Button } from "../../shared/ui/Button";
import { useDialog } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";

/** The classes of a CSS module that style a dialog of the scan tab: `dialog`, `scrim`, `head` and
 * `title`. */
export type ScanDialogClasses = Readonly<Record<string, string | undefined>>;

/** The frame of a dialog of the scan tab: the title and the button that closes it above the
 * content. Esc closes it through the layer, so a question or menu above it takes the key first. */
export function ScanDialog(props: {
  titleId: string;
  title: string;
  closeLabel: string;
  onClose: () => void;
  classes: ScanDialogClasses;
  children: JSX.Element;
}) {
  let dialog: HTMLDivElement | undefined;
  let close: HTMLButtonElement | undefined;
  useDialog(
    props.onClose,
    () => dialog,
    () => close,
  );
  return (
    <Modal
      labelledBy={props.titleId}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={props.classes.dialog ?? ""}
      scrimClass={props.classes.scrim ?? ""}
    >
      <div class={props.classes.head}>
        <h2 id={props.titleId} class={props.classes.title}>
          {props.title}
        </h2>
        <Button ref={(el) => (close = el)} onClick={props.onClose}>
          {props.closeLabel}
        </Button>
      </div>
      {props.children}
    </Modal>
  );
}
