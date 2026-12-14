import { Show, type JSX } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import type { Failure } from "../explorer/failure";
import { MS_PER_SECOND } from "../projects/consts";
import { ago } from "../projects/format";
import { JumpMissing } from "../change/JumpMissing";
import { NOTICE_LIMIT_PARAM } from "./consts";
import type { Outcome } from "./lookup";
import type { Notice, Snapshot } from "./types";
import styles from "./LookupScreen.module.css";

/** The failure of a search, with its code and the button that copies the details. */
export function Reason(props: { failure: Failure | null }) {
  return (
    <Show when={props.failure}>
      {(failure) => (
        <NoticeBox
          class={styles.alert}
          alert
          text={
            failure().code === null
              ? t(I18N_KEYS.LOOKUP_FAILED)
              : errorText(failure().code as ErrorCode)
          }
          code={failure().code}
        />
      )}
    </Show>
  );
}

/** How long ago the scan was made that the answer was read from. */
function scanAge(snapshot: Snapshot): string {
  const now = Date.now();
  return ago(now / MS_PER_SECOND - snapshot.age_seconds, now, currentLanguage());
}

/** What an answer says about itself: how much it found, from which scan, whether it was cut, and
 * the line that says a jump to the explorer did not work. The tables are its children. */
export function Answered(props: {
  snapshot: Snapshot;
  notice: Notice | null;
  summary: string;
  children: JSX.Element;
}) {
  return (
    <>
      <p class={styles.note} role="status">
        {props.summary} · {t(I18N_KEYS.LOOKUP_SNAPSHOT, { when: scanAge(props.snapshot) })}
      </p>
      <Show when={props.notice}>
        {(notice) => (
          <p class={styles.note} role="status">
            {t(I18N_KEYS.LOOKUP_CUT, { limit: notice().params[NOTICE_LIMIT_PARAM] ?? "" })}
          </p>
        )}
      </Show>
      <JumpMissing noteClass={styles.note} alertClass={styles.alert} />
      {props.children}
    </>
  );
}

/** What a question left: the note about its failure, or its answer drawn by `children`. */
export function Result<Answer>(props: {
  outcome: Outcome<Answer> | null;
  children: (answer: Answer) => JSX.Element;
}) {
  return (
    <>
      <Reason failure={props.outcome?.failure ?? null} />
      <Show when={props.outcome?.answer} keyed>
        {(answer) => props.children(answer)}
      </Show>
    </>
  );
}
