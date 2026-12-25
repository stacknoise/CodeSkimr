import { Show } from "solid-js";
import type { ErrorCode } from "../api/error-codes.generated";
import { errorText, t, type MessageKey } from "../i18n/i18n";
import { ALERT_ROLE } from "./consts";
import { ErrorDetails } from "./ErrorDetails";
import styles from "./LoadFailure.module.css";

/** The failure of a read or a check as a box above the screen: the text of its error code, with
 * the code and the button "Copy details" under it. A failure without a code (the server could not
 * be reached) shows `fallback`. Nothing is shown while there is no failure. */
export function LoadFailure(props: {
  failure: { code: ErrorCode | null; details?: Record<string, string> } | null;
  fallback: MessageKey;
}) {
  return (
    <Show when={props.failure}>
      {(failure) => (
        <div class={styles.alert} role={ALERT_ROLE}>
          {failure().code === null
            ? t(props.fallback)
            : errorText(failure().code as ErrorCode, failure().details)}
          <Show when={failure().code}>
            {(code) => (
              <ErrorDetails code={code()} message={errorText(code(), failure().details)} />
            )}
          </Show>
        </div>
      )}
    </Show>
  );
}
