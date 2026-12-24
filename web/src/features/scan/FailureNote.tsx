import { errorText, t, type MessageKey } from "../../shared/i18n/i18n";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { NoticeBox } from "../../shared/ui/NoticeBox";

/** The note about a failure of a release command: the text of its registered code, or `general` if
 * the failure has none, with the code and "Copy details" (blueprint 11.5). */
export function FailureNote(props: { failure: { code: ErrorCode | null }; general: MessageKey }) {
  return (
    <NoticeBox
      alert
      text={props.failure.code === null ? t(props.general) : errorText(props.failure.code)}
      code={props.failure.code}
    />
  );
}
