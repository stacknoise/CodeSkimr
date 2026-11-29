import type { JSX } from "solid-js";
import { Portal } from "solid-js/web";

/** A dialog over a scrim that closes it when it is clicked. The caller gives the focus and the
 * keys (`useLayer`, `useKeydown`, `useDialogFocus`) and the head with the id `labelledBy`. */
export function Modal(props: {
  labelledBy: string;
  onClose: () => void;
  dialogRef: (el: HTMLDivElement) => void;
  /** The class of the dialog box. */
  boxClass: string;
  /** The class of the scrim. */
  scrimClass: string;
  children: JSX.Element;
}) {
  return (
    <Portal>
      <div class={props.scrimClass} onClick={props.onClose} />
      <div
        ref={props.dialogRef}
        class={props.boxClass}
        role="dialog"
        aria-modal="true"
        aria-labelledby={props.labelledBy}
      >
        {props.children}
      </div>
    </Portal>
  );
}
