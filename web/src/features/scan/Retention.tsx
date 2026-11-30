import { Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import type { Failure as Failed } from "../explorer/failure";
import { size } from "../projects/format";
import type { ProjectRow } from "../projects/types";
import { createRetention, deletedBy, validCount } from "./retention";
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

/** The question before a number that deletes scans is saved. */
function Question(props: { answer: RetentionAnswer; state: State; count: number | null }) {
  return (
    <div class={styles.question} role="alert">
      <span>
        {t(I18N_KEYS.SCAN_RETENTION_CONFIRM, { count: deletedBy(props.answer, props.count) })}
      </span>
      <button
        type="button"
        class={styles.button}
        onClick={() => void props.state.save(props.count)}
      >
        {t(I18N_KEYS.SCAN_RETENTION_CONFIRM_SAVE)}
      </button>
      <button type="button" class={styles.button} onClick={() => props.state.setAsking(undefined)}>
        {t(I18N_KEYS.SCAN_RETENTION_CANCEL)}
      </button>
    </div>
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
        onClick={() => props.state.request(count() ?? null)}
      >
        {t(I18N_KEYS.SCAN_RETENTION_SAVE)}
      </button>
      <button
        type="button"
        class={styles.button}
        disabled={!props.answer.own}
        title={props.answer.own ? undefined : t(I18N_KEYS.SCAN_RETENTION_DEFAULT_ALREADY)}
        onClick={() => props.state.request(null)}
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
 * from, and a field to change it. A number that deletes scans asks first; nothing is deleted
 * before the next scan. */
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
            <Show when={state.asking() !== undefined}>
              <Question answer={answer()} state={state} count={state.asking() ?? null} />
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
