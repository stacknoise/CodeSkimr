import { Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import type { Failure as Failed } from "../explorer/failure";
import { busyReason } from "../projects/busy";
import { size } from "../projects/format";
import type { ProjectRow } from "../projects/types";
import { Button } from "../../shared/ui/Button";
import { BYTES_PER_MB } from "./consts";
import { createRetention, validCount } from "./keptScans";
import type { RetentionAnswer } from "./types";
import styles from "./Retention.module.css";
import { TextInput } from "../../shared/ui/TextInput";

export type State = ReturnType<typeof createRetention>;

/** Why the numbers cannot be saved now: a scan of the project runs and holds its write lock. */
function offReason(row: ProjectRow): string | undefined {
  return row.running ? t(I18N_KEYS.SCAN_BUSY_REASON) : busyReason(row.id);
}

/** Warns that the file of the project is larger than `snapshots.warn_size_mb` and says what helps
 * (ADR 0272). */
export function SizeWarning(props: { bytes: number; answer: RetentionAnswer }) {
  const language = () => currentLanguage();
  return (
    <p class={styles.pending} role="status">
      {t(I18N_KEYS.SCAN_SIZE_WARNING, {
        size: size(props.bytes, language()),
        limit: size(props.answer.warn_size_mb * BYTES_PER_MB, language()),
      })}
    </p>
  );
}

/** What the field with a number and its two buttons need. */
interface NumberField {
  label: string;
  max: number;
  /** The number that is saved now. */
  saved: number;
  /** Whether the project chose it, not the default. */
  own: boolean;
  draft: string;
  setDraft: (value: string) => void;
  save: (count: number | null) => Promise<void>;
  /** Why the field is off (a scan of the project runs), or `undefined`. */
  off?: string | undefined;
}

/** Why saving is off for the number in the field, or `undefined` if it is possible. */
function saveOffReason(count: number | undefined, field: NumberField): string | undefined {
  if (field.off !== undefined) return field.off;
  if (count === undefined) return t(I18N_KEYS.SCAN_RETENTION_INVALID, { max: field.max });
  return count === field.saved ? t(I18N_KEYS.SCAN_RETENTION_SAVED_ALREADY) : undefined;
}

/** The field with a number and the buttons that save it or go back to the default. */
function Editor(props: { field: NumberField }) {
  const count = () => validCount(props.field.draft, props.field.max);
  const saveReason = () => saveOffReason(count(), props.field);
  return (
    <div class={styles.edit} role="group" aria-label={props.field.label}>
      <label class={styles.label}>
        {props.field.label}
        <TextInput
          mono
          type="number"
          class={styles.input}
          min={1}
          max={props.field.max}
          value={props.field.draft}
          disabled={props.field.off !== undefined}
          aria-invalid={count() === undefined}
          title={t(I18N_KEYS.SCAN_RETENTION_INVALID, { max: props.field.max })}
          onInput={(event) => props.field.setDraft(event.currentTarget.value)}
        />
      </label>
      <Button
        disabled={saveReason() !== undefined}
        title={saveReason()}
        onClick={() => void props.field.save(count() ?? null)}
      >
        {t(I18N_KEYS.SCAN_RETENTION_SAVE)}
      </Button>
      <Button
        disabled={!props.field.own || props.field.off !== undefined}
        title={
          props.field.off ??
          (props.field.own ? undefined : t(I18N_KEYS.SCAN_RETENTION_DEFAULT_ALREADY))
        }
        onClick={() => void props.field.save(null)}
      >
        {t(I18N_KEYS.SCAN_RETENTION_DEFAULT)}
      </Button>
    </div>
  );
}

/** The field of the number of last scans (ADR 0155). */
function recentField(answer: RetentionAnswer, state: State, off?: string): NumberField {
  return {
    label: t(I18N_KEYS.SCAN_RECENT_LABEL),
    max: answer.recent_max,
    saved: answer.recent,
    own: answer.recent_own,
    draft: state.recentDraft(),
    setDraft: state.setRecentDraft,
    save: state.saveRecent,
    off,
  };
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

/** The number of last scans: the field and where the number comes from (ADR 0155). */
function RecentPart(props: { answer: RetentionAnswer; state: State; off?: string | undefined }) {
  return (
    <>
      <Editor field={recentField(props.answer, props.state, props.off)} />
      <p class={styles.note}>
        {props.answer.recent_own
          ? t(I18N_KEYS.SCAN_RECENT_SOURCE_OWN)
          : t(I18N_KEYS.SCAN_RECENT_SOURCE_DEFAULT, { count: props.answer.recent_default })}
        {" · "}
        {t(I18N_KEYS.SCAN_RECENT_HINT, { max: props.answer.recent_max })}
      </p>
    </>
  );
}

/** What no number does and what helps: snapshots are deleted by the user in the list, the tab warns
 * when the file grows, and "Shrink file" gives the room back (ADR 0272). */
function SnapshotsPart(props: { answer: RetentionAnswer }) {
  return (
    <>
      <p class={styles.note}>
        {t(I18N_KEYS.SCAN_RETENTION_NOTE, {
          limit: size(props.answer.warn_size_mb * BYTES_PER_MB, currentLanguage()),
        })}
      </p>
      <p class={styles.note}>{t(I18N_KEYS.SCAN_RETENTION_SHRINK_HINT)}</p>
    </>
  );
}

/** The section in the dialog of the settings (ADR 0155, ADR 0272): how many last scans the list
 * shows, where the number comes from and a field to change it, and what happens to the snapshots. */
export function Retention(props: { row: ProjectRow; state: State }) {
  const state = props.state;
  return (
    <section class={styles.card} aria-label={t(I18N_KEYS.SCAN_RETENTION_TITLE)}>
      <Show when={state.answer.error}>
        <p class={styles.note} role="status">
          {t(I18N_KEYS.SCAN_RETENTION_FAILED)}
        </p>
      </Show>
      <Show when={state.answer.error ? undefined : state.answer.latest}>
        {(answer) => (
          <>
            <RecentPart answer={answer()} state={state} off={offReason(props.row)} />
            <SnapshotsPart answer={answer()} />
          </>
        )}
      </Show>
      <Show when={state.failure()}>{(failure) => <Failure failure={failure()} />}</Show>
    </section>
  );
}
