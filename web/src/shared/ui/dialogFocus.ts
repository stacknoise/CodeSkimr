import { onCleanup, onMount } from "solid-js";
import { useLayer } from "../keys/layers";
import { useKeydown } from "../keys/keydown";
import { FOCUSABLE, TAB_KEY } from "./consts";

/** Keeps Tab inside the dialog: from the last field it goes to the first, and back. */
function trapTab(event: KeyboardEvent, dialog: HTMLElement | undefined): void {
  if (event.key !== TAB_KEY || dialog === undefined) {
    return;
  }
  const fields = Array.from(dialog.querySelectorAll<HTMLElement>(FOCUSABLE));
  const first = fields[0];
  const last = fields[fields.length - 1];
  const edge = event.shiftKey ? first : last;
  if (first !== undefined && last !== undefined && document.activeElement === edge) {
    event.preventDefault();
    (event.shiftKey ? last : first).focus();
  }
}

/** The focus of a modal dialog: it starts on `initial` (if given), Tab stays inside, and when the
 * dialog closes the focus goes back to where it was when the dialog opened. */
export function useDialogFocus(
  dialog: () => HTMLElement | undefined,
  initial?: () => HTMLElement | undefined,
): void {
  const before = document.activeElement;
  useKeydown((event) => trapTab(event, dialog()));
  onMount(() => initial?.()?.focus());
  onCleanup(() => {
    if (before instanceof HTMLElement && before.isConnected) {
      before.focus();
    }
  });
}

/** The key that closes a dialog. */
const CLOSE_KEY = "Escape";

/** What every dialog needs: it is a layer of its own, the key Esc closes it (a layer above it takes
 * the key first), and the focus starts on `initial`, stays inside and returns on close. */
export function useDialog(
  onClose: () => void,
  dialog: () => HTMLElement | undefined,
  initial?: () => HTMLElement | undefined,
): void {
  useLayer(() => true);
  useKeydown((event) => {
    if (event.key === CLOSE_KEY) {
      onClose();
    }
  });
  useDialogFocus(dialog, initial);
}
