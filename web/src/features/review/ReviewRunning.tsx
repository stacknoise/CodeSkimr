import { createSignal, For, onCleanup } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import { ReviewCode } from "./ReviewCode";
import {
  CLOCK_PAD,
  CLOCK_SEPARATOR,
  MS_PER_SECOND,
  PROVIDER_KEY,
  REVIEW_TICK_MS,
  SECOND_DIGITS,
  SECONDS_PER_MINUTE,
} from "./consts";
import { reviewPreview } from "./review";
import styles from "./Review.module.css";

/** The seconds of the running time as "m:ss" (mock 112). */
export function clock(seconds: number): string {
  const minutes = Math.floor(seconds / SECONDS_PER_MINUTE);
  const rest = String(seconds % SECONDS_PER_MINUTE).padStart(SECOND_DIGITS, CLOCK_PAD);
  return [minutes, rest].join(CLOCK_SEPARATOR);
}

/** The state of a step of the progress list. The server tells only that the review runs, so the
 * first two steps are done (they happen before the answer is awaited) and the third is under way. */
const STEP = { done: "done", on: "on", todo: "todo" } as const;
const STEPS = [
  { key: I18N_KEYS.REVIEW_STEP_COLLECTED, state: STEP.done },
  { key: I18N_KEYS.REVIEW_STEP_SENT, state: STEP.done },
  { key: I18N_KEYS.REVIEW_STEP_WAITING, state: STEP.on },
  { key: I18N_KEYS.REVIEW_STEP_PREPARING, state: STEP.todo },
] as const;

/** The detail on the right of each step, from the preview that was shown before the start. */
function detailOf(index: number): string {
  const shown = reviewPreview();
  const key = PROVIDER_KEY[shown?.provider ?? ""];
  if (shown === null) {
    return "";
  }
  return [
    t(I18N_KEYS.REVIEW_STEP_COLLECTED_DETAIL, { lines: shown.lines }),
    t(I18N_KEYS.REVIEW_STEP_SENT_DETAIL, { provider: key === undefined ? "" : t(key) }),
    shown.model,
    "",
  ][index] as string;
}

/** The list of steps with a counter of the running time and a moving bar. */
function Progress(props: { since: number }) {
  const [now, setNow] = createSignal(Date.now());
  const timer = setInterval(() => setNow(Date.now()), REVIEW_TICK_MS);
  onCleanup(() => clearInterval(timer));
  const seconds = () => Math.max(0, Math.floor((now() - props.since) / MS_PER_SECOND));
  return (
    <section class={styles.card} aria-label={t(I18N_KEYS.REVIEW_RUNNING_HEADING)}>
      <div class={styles.head}>
        <h4 class={styles.heading}>{t(I18N_KEYS.REVIEW_RUNNING_HEADING)}</h4>
        <span role="timer">{clock(seconds())}</span>
      </div>
      <ol class={styles.steps}>
        <For each={STEPS}>
          {(step, index) => (
            <li class={cx(styles.step, step.state === STEP.on && styles.stepOn)}>
              <span
                class={cx(
                  styles.mark,
                  step.state === STEP.done && styles.markDone,
                  step.state === STEP.on && styles.markOn,
                )}
              />
              {t(step.key)}
              <span class={styles.stepDetail}>{detailOf(index())}</span>
            </li>
          )}
        </For>
      </ol>
      <div class={styles.bar} />
    </section>
  );
}

/** The running view (mock 112): the steps, the button that ends the request and the code. The page
 * may be left; the review goes on. */
export function ReviewRunning(props: { since: number; canCancel: boolean; onCancel: () => void }) {
  return (
    <>
      <p class={styles.dim}>{t(I18N_KEYS.REVIEW_RUNNING_TIP)}</p>
      <div class={styles.grid}>
        <Progress since={props.since} />
        <section class={styles.card}>
          <h4 class={styles.heading}>{t(I18N_KEYS.REVIEW_CODE_HEADING)}</h4>
          <ReviewCode lines={reviewPreview()?.code ?? []} />
        </section>
      </div>
      <div class={styles.row}>
        <Button disabled={!props.canCancel} onClick={() => props.onCancel()}>
          {t(I18N_KEYS.REVIEW_CANCEL)}
        </Button>
        <span class={styles.dim}>{t(I18N_KEYS.REVIEW_CANCEL_NOTE)}</span>
      </div>
    </>
  );
}
