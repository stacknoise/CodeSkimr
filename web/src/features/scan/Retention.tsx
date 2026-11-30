import { Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import type { Failure as Failed } from "../explorer/failure";
import { size } from "../projects/format";
import type { ProjectRow } from "../projects/types";
import { createRetention, deletedBy, validCount } from "./keptScans";
import type { RetentionAnswer } from "./types";
import styles from "./Retention.module.css";

type State = ReturnType<typeof createRetention>;

/** An estimate of the room one scan takes in the file: the file divided by the scans it holds. */
function copyText(row: ProjectRow, answer: RetentionAnswer): string | undefined {
  const bytes = row.database?.size_bytes ?? 0;
  return bytes > 0 && answer.kept > 0
    ? t(I18N_KEYS.SCAN_RETENTION_COPY, { size: size(bytes / answer.kept, currentLanguage()) })
    : undefined;
}

/** Tells that the next scan deletes the scans beyond the saved number. Shown for as long as the
 * project holds more scans than it keeps, so it is still there after a reload. */
function Pending(props: { answer: RetentionAnswer }) {
  return (
    <p class={styles.pending} role="status">
      {t(I18N_KEYS.SCAN_RETENTION_CONFIRM, { count: deletedBy(props.answer, props.answer.count) })}
    </p>
  );
}

/** Why saving is off for the number in the field, or `undefined` if it is possible. */
function saveOffReason(count: number | undefined, answer: RetentionAnswer): string | undefined {
  if (count === undefined) return t(I18N_KEYS.SCAN_RETENTION_INVALID, { max: answer.max });
  return count === answer.count ? t(I18N_KEYS.SCAN_RETENTION_SAVED_ALREADY) : undefined;
}

/** The field with the number and the buttons that save it or go back to the default. */
function Editor(props: { answer: RetentionAnswer; state: State }) {
  const count = () => validCount(props.state.draft(), props.answer.max);
  const saveReason = () => saveOffReason(count(), props.answer);
  return (
    <div class={styles.edit}>
      <label class={styles.label}>
        {t(I18N_KEYS.SCAN_RETENTION_LABEL)}
        <input
          type="number"
          class={styles.input}
          min={1}
          max={props.answer.max}
          value={props.state.draft()}
          aria-invalid={count() === undefined}
          title={t(I18N_KEYS.SCAN_RETENTION_INVALID, { max: props.answer.max })}
          onInput={(event) => props.state.setDraft(event.currentTarget.value)}
        />
      </label>
      <button
        type="button"
        class={styles.button}
        disabled={saveReason() !== undefined}
        title={saveReason()}
        onClick={() => void props.state.save(count() ?? null)}
      >
        {t(I18N_KEYS.SCAN_RETENTION_SAVE)}
      </button>
      <button
        type="button"
        class={styles.button}
        disabled={!props.answer.own}
        title={props.answer.own ? undefined : t(I18N_KEYS.SCAN_RETENTION_DEFAULT_ALREADY)}
        onClick={() => void props.state.save(null)}
      >
        {t(I18N_KEYS.SCAN_RETENTION_DEFAULT)}
      </button>
    </div>
  );
}

/** What went wrong with saving, with its code. */
function Failure(props: { failure: Failed }) {
  const code = () => props.failure.code;
  return (
    <NoticeBox
      alert
      text={code() === null ? t(I18N_KEYS.SCAN_RETENTION_FAILED) : errorText(code() as ErrorCode)}
      code={code()}
    />
  );
}

/** The card "Kept scans" (ADR 0133): how many scans the project keeps, where the number comes
 * from, and a field to change it. The number is saved at once; scans beyond it are deleted by
 * the next scan, and a note says how many. */
export function Retention(props: { row: ProjectRow }) {
  const state = createRetention(() => props.row);
  return (
    <section class={styles.card} aria-label={t(I18N_KEYS.SCAN_RETENTION_TITLE)}>
      <h3 class={styles.title}>{t(I18N_KEYS.SCAN_RETENTION_TITLE)}</h3>
      <Show when={state.answer.error}>
        <p class={styles.note} role="status">
          {t(I18N_KEYS.SCAN_RETENTION_FAILED)}
        </p>
      </Show>
      <Show when={state.answer.error ? undefined : state.answer.latest}>
        {(answer) => (
          <>
            <p class={styles.note}>
              {answer().own
                ? t(I18N_KEYS.SCAN_RETENTION_SOURCE_OWN)
                : t(I18N_KEYS.SCAN_RETENTION_SOURCE_DEFAULT, { count: answer().default })}
              {" · "}
              {t(I18N_KEYS.SCAN_RETENTION_HELD, { kept: answer().kept, max: answer().max })}
            </p>
            <Editor answer={answer()} state={state} />
            <Show when={deletedBy(answer(), answer().count) > 0}>
              <Pending answer={answer()} />
            </Show>
            <Show when={copyText(props.row, answer())}>
              {(text) => <p class={styles.note}>{text()}</p>}
            </Show>
            <p class={styles.note}>{t(I18N_KEYS.SCAN_RETENTION_SHRINK_HINT)}</p>
          </>
        )}
      </Show>
      <Show when={state.failure()}>{(failure) => <Failure failure={failure()} />}</Show>
    </section>
  );
}
