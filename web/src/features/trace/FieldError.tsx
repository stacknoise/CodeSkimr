import { Show } from "solid-js";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { ErrorNote } from "../../shared/ui/ErrorDetails";
import type { Failure } from "../explorer/failure";

/** The line under the input when the stack trace could not be read: the text of the registered
 * code, else a general one. */
export function FieldError(props: { failure: Failure | null }) {
  return (
    <Show when={props.failure}>
      {(problem) => {
        const code = () => problem().code;
        return (
          <ErrorNote
            message={code() === null ? t(I18N_KEYS.TRACE_FAILED) : errorText(code() as ErrorCode)}
            code={code()}
          />
        );
      }}
    </Show>
  );
}
