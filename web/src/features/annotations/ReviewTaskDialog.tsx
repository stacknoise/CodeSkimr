import { createSignal, onMount, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { useDialog } from "../../shared/ui/dialogFocus";
import { ErrorNote } from "../../shared/ui/ErrorDetails";
import { Modal } from "../../shared/ui/Modal";
import { TextInput } from "../../shared/ui/TextInput";
import { addTask } from "./api";
import {
  type AnnotationOrigin,
  MS_PER_SECOND,
  ORIGIN,
  REVIEW_TASK_PARAGRAPH,
  REVIEW_TASK_ROWS,
  REVIEW_TASK_TITLE_ID,
} from "./consts";
import { shortDate } from "./format";
import { failureView, type FailureView } from "./panelState";
import { useScanLock } from "./InProject";
import { change } from "./store";
import type { Target } from "./types";
import styles from "./ReviewTaskDialog.module.css";

/** What a task needs of a finding of the AI code review (ADR 0257). The lines may be missing. */
export interface ReviewFinding {
  title: string;
  text: string;
  first_line: number | null;
  last_line: number | null;
}

/** The lines of a finding as words, `null` if it names none. */
export function linesText(finding: ReviewFinding): string | null {
  const { first_line: first, last_line: last } = finding;
  if (first === null) {
    return null;
  }
  return last === null || last === first
    ? t(I18N_KEYS.REVIEW_TASK_LINE, { line: first })
    : t(I18N_KEYS.REVIEW_TASK_LINES, { first, last });
}

/** The line under the description that names the lines and the source, as plain text. */
export function sourceLine(finding: ReviewFinding, now: number): string {
  const date = shortDate(now, currentLanguage());
  const lines = linesText(finding);
  return lines === null
    ? t(I18N_KEYS.REVIEW_TASK_SOURCE_PLAIN, { date })
    : t(I18N_KEYS.REVIEW_TASK_SOURCE, { lines, date });
}

/** The description a task gets from a finding: its text and the source line. */
export function descriptionOf(finding: ReviewFinding, now: number): string {
  return `${finding.text}${REVIEW_TASK_PARAGRAPH}${sourceLine(finding, now)}`;
}

/** What the dialog holds: the fields, and what happens when the task is created. */
function useReviewTask(props: {
  project: number;
  target: Target;
  finding: ReviewFinding;
  origin: AnnotationOrigin;
  onClose: () => void;
}) {
  const [title, setTitle] = createSignal(props.finding.title);
  const [text, setText] = createSignal(
    props.origin === ORIGIN.user
      ? props.finding.text
      : descriptionOf(props.finding, Date.now() / MS_PER_SECOND),
  );
  const [busy, setBusy] = createSignal(false);
  const [error, setError] = createSignal<FailureView | null>(null);
  const create = async () => {
    setBusy(true);
    const failure = await change(props.project, () =>
      addTask(props.project, props.target, {
        title: title().trim(),
        text: text().trim(),
        origin: props.origin,
      }),
    );
    setBusy(false);
    if (failure === null) {
      props.onClose();
    } else {
      setError(failureView(failure));
    }
  };
  return { title, setTitle, text, setText, busy, error, create };
}

/** The fields of the dialog: title, description, the chip of the origin and the note. */
function Fields(props: {
  state: ReturnType<typeof useReviewTask>;
  origin: AnnotationOrigin;
  first: (el: HTMLInputElement) => void;
}) {
  const state = () => props.state;
  return (
    <div class={styles.body}>
      <label class={styles.field}>
        <span class={styles.label}>{t(I18N_KEYS.REVIEW_TASK_FIELD_TITLE)}</span>
        <TextInput
          ref={props.first}
          value={state().title()}
          onInput={(event) => state().setTitle(event.currentTarget.value)}
        />
      </label>
      <label class={styles.field}>
        <span class={styles.label}>{t(I18N_KEYS.REVIEW_TASK_FIELD_TEXT)}</span>
        <textarea
          class={styles.text}
          rows={REVIEW_TASK_ROWS}
          value={state().text()}
          onInput={(event) => state().setText(event.currentTarget.value)}
        />
      </label>
      <Show when={props.origin === ORIGIN.aiReview}>
        <span class={styles.chip}>{t(I18N_KEYS.ANNOTATIONS_ORIGIN_AI_REVIEW)}</span>
        <p class={styles.note}>{t(I18N_KEYS.REVIEW_TASK_NOTE)}</p>
      </Show>
      <Show when={state().error()}>
        {(failure) => <ErrorNote message={failure().text} code={failure().code} />}
      </Show>
    </div>
  );
}

/** The buttons of the dialog; "Add task" is off while a scan runs, while it saves and without a
 * title. */
function Foot(props: { state: ReturnType<typeof useReviewTask>; onClose: () => void }) {
  const lock = useScanLock();
  return (
    <div class={styles.actions}>
      <Button onClick={props.onClose}>{t(I18N_KEYS.REVIEW_TASK_CANCEL)}</Button>
      <PrimaryButton
        title={lock.title}
        disabled={props.state.busy() || props.state.title().trim() === "" || lock.disabled}
        onClick={() => void props.state.create()}
      >
        {t(props.state.busy() ? I18N_KEYS.REVIEW_TASK_SAVING : I18N_KEYS.REVIEW_TASK_CREATE)}
      </PrimaryButton>
    </div>
  );
}

/** The dialog "Add task" of mock 114: title and description come from the finding and may be
 * changed. Only the task is saved, and no code of the review. The origin is `ai_review` for a
 * finding of the AI code review (the default) and `user` for a task the reviewer writes. */
export function ReviewTaskDialog(props: {
  project: number;
  target: Target;
  finding: ReviewFinding;
  origin?: AnnotationOrigin;
  onClose: () => void;
}) {
  const origin = () => props.origin ?? ORIGIN.aiReview;
  const state = useReviewTask({ ...props, origin: origin() });
  let dialog: HTMLDivElement | undefined;
  let first: HTMLInputElement | undefined;
  useDialog(
    () => props.onClose(),
    () => dialog,
    () => first,
  );
  onMount(() => first?.select());
  return (
    <Modal
      labelledBy={REVIEW_TASK_TITLE_ID}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <header class={styles.head}>
        <h2 id={REVIEW_TASK_TITLE_ID} class={styles.title}>
          {t(I18N_KEYS.REVIEW_TASK_TITLE)}
        </h2>
        <p class={styles.symbol}>{t(I18N_KEYS.REVIEW_TASK_FOR, { symbol: props.target.name })}</p>
      </header>
      <Fields state={state} origin={origin()} first={(el) => (first = el)} />
      <Foot state={state} onClose={props.onClose} />
    </Modal>
  );
}
