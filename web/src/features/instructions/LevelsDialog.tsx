import type { JSX } from "solid-js";
import { FIRST_CONTROL } from "./consts";
import { SubmitActions, TransferDialog } from "./TransferDialog";

/** The frame of the dialogs of all levels: the title, the content, and the buttons "Cancel" and
 * the one that does the work. The focus goes to the first control of the content. */
export function LevelsDialog(props: {
  title: string;
  onClose: () => void;
  submit: { label: string; disabled: boolean; run: () => void };
  children: JSX.Element;
}) {
  let body: HTMLDivElement | undefined;
  return (
    <TransferDialog
      title={props.title}
      onClose={props.onClose}
      first={() => body?.querySelector<HTMLElement>(FIRST_CONTROL) ?? body}
      actions={<SubmitActions onClose={props.onClose} submit={props.submit} />}
    >
      <div ref={(el) => (body = el)}>{props.children}</div>
    </TransferDialog>
  );
}

/** The main button of a dialog of all levels: off while it works or while nothing is ticked. */
export function submitOf(
  label: string,
  state: { busy: () => boolean; chosen: () => readonly unknown[]; run: () => Promise<void> },
) {
  return {
    label,
    disabled: state.busy() || state.chosen().length === 0,
    run: () => void state.run(),
  };
}
