import { Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { jumpFailure, jumpMissing } from "./jump";

/** The line that says a symbol could not be shown in the explorer: the newest scan lacks it, or
 * the call failed (then with its code and the button that copies the details). The classes are
 * those of the screen that shows it. */
export function JumpMissing(props: {
  noteClass: string | undefined;
  alertClass: string | undefined;
}) {
  return (
    <>
      <Show when={jumpMissing()}>
        {(name) => (
          <p class={props.noteClass} role="status">
            {t(I18N_KEYS.CHANGE_JUMP_MISSING, { name: name() })}
          </p>
        )}
      </Show>
      <Show when={jumpFailure()}>
        {(failure) => (
          <NoticeBox
            class={props.alertClass}
            alert
            text={
              failure().code === null
                ? t(I18N_KEYS.CHANGE_JUMP_FAILED)
                : errorText(failure().code as ErrorCode)
            }
            code={failure().code}
          />
        )}
      </Show>
    </>
  );
}
