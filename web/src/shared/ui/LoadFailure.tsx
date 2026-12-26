import { Show } from "solid-js";
import type { ErrorCode } from "../api/error-codes.generated";
import { I18N_KEYS } from "../i18n/keys";
import { errorText, t, type MessageKey } from "../i18n/i18n";
import { serverReachable } from "../session/session";
import { Button } from "./Button";
import { ALERT_ROLE } from "./consts";
import { ErrorDetails } from "./ErrorDetails";
import styles from "./LoadFailure.module.css";

/** The failure of a read or a check as a box above the screen: the text of its error code, with
 * the code and the button "Copy details" under it. A failure without a code shows `fallback`, or
 * says that the app cannot be reached if the status bar knows that, and offers "Try again", which
 * opens the page again and so reads every view again. Nothing is shown while there is no failure. */
export function LoadFailure(props: {
  failure: { code: ErrorCode | null; details?: Record<string, string> } | null;
  fallback: MessageKey;
}) {
  return (
    <Show when={props.failure}>
      {(failure) => (
        <div class={styles.alert} role={ALERT_ROLE}>
          {failure().code === null
            ? t(serverReachable() ? props.fallback : I18N_KEYS.APP_LOAD_FAILED_OFFLINE)
            : errorText(failure().code as ErrorCode, failure().details)}
          <Show when={failure().code === null}>
            <Button small onClick={() => window.location.reload()}>
              {t(I18N_KEYS.APP_ERROR_RETRY)}
            </Button>
          </Show>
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
