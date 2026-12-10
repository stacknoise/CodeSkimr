import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import type { Failure } from "../explorer/failure";
import styles from "./Instructions.module.css";

/** A failure as a boxed note with the words of its code (or a general sentence when the server
 * could not be reached) and the code with the button that copies the details. */
export function Problem(props: { failure: Failure }) {
  const text = () =>
    props.failure.code === null
      ? t(I18N_KEYS.INSTR_FAILED)
      : errorText(props.failure.code as ErrorCode);
  return (
    <NoticeBox
      class={styles.alert}
      alert
      title={t(I18N_KEYS.INSTR_ERROR_TITLE)}
      text={text()}
      code={props.failure.code}
    />
  );
}
