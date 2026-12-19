import { createSignal, For, onCleanup, Show } from "solid-js";
import { codeText, currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { BareButton, Button, PrimaryButton } from "../../shared/ui/Button";
import { ErrorDetails } from "../../shared/ui/ErrorDetails";
import { cx } from "../../shared/ui/cx";
import { JOB_STATUS } from "../scan/consts";
import { cancelJob, stopAsked } from "../scan/jobs";
import { spanText } from "../jobs/view";
import { CLOSE_MARK, MS_PER_SECOND } from "./consts";
import { closeEntry, reviewEntries, viewEntry, type ReviewEntry } from "./review";
import styles from "./ReviewEntries.module.css";

/** The clock of the running entries: one tick a second while any entry is shown. */
function useNow(): () => number {
  const [now, setNow] = createSignal(Date.now());
  const timer = setInterval(() => setNow(Date.now()), MS_PER_SECOND);
  onCleanup(() => clearInterval(timer));
  return now;
}

/** The headline of an entry by its state. */
function headline(entry: ReviewEntry): string {
  if (entry.status === JOB_STATUS.running) {
    return t(I18N_KEYS.REVIEW_ENTRY_RUNNING);
  }
  if (entry.status === JOB_STATUS.failed) {
    return t(I18N_KEYS.REVIEW_ENTRY_FAILED);
  }
  return t(
    entry.status === JOB_STATUS.cancelled
      ? I18N_KEYS.REVIEW_ENTRY_CANCELLED
      : I18N_KEYS.REVIEW_ENTRY_DONE,
  );
}

/** The line under the headline: the symbol, and how long it runs or how many findings it has. The
 * review is not stored, and the line says so. */
function detail(entry: ReviewEntry, now: number): string {
  if (entry.status === JOB_STATUS.running) {
    return t(I18N_KEYS.REVIEW_ENTRY_RUNNING_LINE, {
      symbol: entry.symbol,
      time: spanText(Math.max(0, now - entry.startedMs), currentLanguage()),
    });
  }
  if (entry.status === JOB_STATUS.finished && entry.findings !== null) {
    return t(I18N_KEYS.REVIEW_ENTRY_DONE_LINE, {
      symbol: entry.symbol,
      count: entry.findings,
    });
  }
  return t(I18N_KEYS.REVIEW_ENTRY_ENDED_LINE, { symbol: entry.symbol });
}

/** The button of an entry: "Cancel" while it runs, "View" when it is done, and what failed shows
 * its code with "Copy details". An entry that was cancelled has none. */
function Action(props: { entry: ReviewEntry }) {
  const entry = () => props.entry;
  return (
    <Show
      when={entry().status === JOB_STATUS.running}
      fallback={
        <Show when={entry().status === JOB_STATUS.finished}>
          <PrimaryButton small onClick={() => void viewEntry(entry())}>
            {t(I18N_KEYS.REVIEW_ENTRY_VIEW)}
          </PrimaryButton>
        </Show>
      }
    >
      <Button small disabled={stopAsked(entry().id)} onClick={() => void cancelJob(entry().id)}>
        {t(I18N_KEYS.REVIEW_ENTRY_CANCEL)}
      </Button>
    </Show>
  );
}

/** The details of a failed review: the code and the button that copies it, never the text that was
 * sent or the answer (ADR 0257, point 7). */
function Failure(props: { code: string | null }) {
  return (
    <Show when={props.code}>
      {(code) => <ErrorDetails code={code() as ErrorCode} message={codeText(code())} />}
    </Show>
  );
}

/** One entry of the section (mock 115 B): a dot for the state, the headline, the line and the
 * button; an ended entry has a cross that closes it. */
function Entry(props: { entry: ReviewEntry; now: number }) {
  const entry = () => props.entry;
  const ended = () => entry().status !== JOB_STATUS.running;
  return (
    <li class={styles.entry} data-review={entry().id}>
      <span class={cx(styles.dot, styles[entry().status])} aria-hidden={true} />
      <div class={styles.text}>
        <b>{headline(entry())}</b>
        <p class={styles.line}>{detail(entry(), props.now)}</p>
        <Show when={entry().status === JOB_STATUS.failed}>
          <Failure code={entry().code} />
        </Show>
      </div>
      <Action entry={entry()} />
      <Show when={ended()}>
        <BareButton
          class={styles.close}
          aria-label={t(I18N_KEYS.REVIEW_ENTRY_CLOSE_LABEL, { symbol: entry().symbol })}
          title={t(I18N_KEYS.REVIEW_ENTRY_CLOSE)}
          onClick={() => closeEntry(entry().id)}
        >
          {CLOSE_MARK}
        </BareButton>
      </Show>
    </li>
  );
}

/** The section of the message panel with the AI code reviews of the project (ADR 0257, point 9):
 * what runs, what is done and what failed. Nothing is drawn without an entry. */
export function ReviewEntries(props: { project: number }) {
  const now = useNow();
  const entries = () => reviewEntries(props.project);
  return (
    <Show when={entries().length > 0}>
      <section class={styles.section} aria-label={t(I18N_KEYS.REVIEW_ENTRY_SECTION)}>
        <h3 class={styles.heading}>{t(I18N_KEYS.REVIEW_ENTRY_SECTION)}</h3>
        <ul class={styles.list}>
          <For each={entries()}>{(entry) => <Entry entry={entry} now={now()} />}</For>
        </ul>
      </section>
    </Show>
  );
}
