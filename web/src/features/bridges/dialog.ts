import { createSignal } from "solid-js";
import { forgetSaveFailure } from "./bridges";
import type { RuleInput } from "./types";

/** What the open dialog does: change the rule at `index` (a new one when `null`), starting from
 * `draft` where it has one, or delete the rule at `index`. */
export interface BridgeDialog {
  index: number | null;
  draft: RuleInput | null;
  remove: boolean;
}

const [target, setTarget] = createSignal<BridgeDialog | null>(null);

/** The dialog that is open, `null` if none is. */
export const dialogTarget = target;

/** Opens a dialog. */
export function openDialog(next: BridgeDialog): void {
  forgetSaveFailure();
  setTarget(next);
}

/** Closes the dialog and forgets its failure. */
export function closeDialog(): void {
  setTarget(null);
  forgetSaveFailure();
}
