import { I18N_KEYS } from "../../shared/i18n/keys";
import type { MessageKey } from "../../shared/i18n/i18n";
import { COPY } from "../../shared/ui/consts";
import type { CopyState } from "../../shared/ui/copier";

/** The text of a "Copy as Markdown" button for the state of the last copy. */
export function copyLabelKey(state: CopyState, refused = false): MessageKey {
  if (state === COPY.copied && !refused) {
    return I18N_KEYS.CHANGE_VIEW_COPY_DONE;
  }
  return refused || state === COPY.failed
    ? I18N_KEYS.CHANGE_VIEW_COPY_FAILED
    : I18N_KEYS.CHANGE_VIEW_COPY;
}
