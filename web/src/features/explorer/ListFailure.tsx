import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t, type MessageKey } from "../../shared/i18n/i18n";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { failed } from "./failure";

/** A list that could not be read, said with the text of its registered code, or with `general`
 * when the failure has none. */
export function ListFailure(props: { error: unknown; general: MessageKey }) {
  const problem = () => failed(props.error);
  return (
    <NoticeBox
      alert
      text={problem().code === null ? t(props.general) : errorText(problem().code as ErrorCode)}
      code={problem().code}
    />
  );
}
