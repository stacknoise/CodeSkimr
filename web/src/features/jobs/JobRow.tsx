import { createSignal, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { Icon } from "../../shared/ui/Icon";
import { ICON_SIZE_MEDIUM } from "../../shared/ui/consts";
import { JOB_STATUS, ORIGIN_MCP } from "../scan/consts";
import { cancelJob, isOpen, jobsClock, stopAsked } from "../scan/jobs";
import type { JobInfo } from "../scan/jobs";
import { statusText } from "../scan/jobsView";
import {
  PERCENT_FULL,
  STATUS_ICON,
  STATUS_ICON_UNKNOWN,
  STATUS_TONE,
  TONE_UNKNOWN,
} from "./consts";
import { DetailsButton, hasFailure, JobFailure } from "./JobFailure";
import { canRetry, retryBlocked, retryJob } from "./retry";
import { detailOf, metaOf, titleOf } from "./view";
import styles from "./JobRow.module.css";

/** The round icon of a row: it turns while the job runs. */
function RowIcon(props: { job: JobInfo }) {
  const tone = () => STATUS_TONE[props.job.status] ?? TONE_UNKNOWN;
  return (
    <span
      class={cx(
        styles.icon,
        styles[tone()],
        props.job.status === JOB_STATUS.running && styles.spin,
      )}
    >
      <Icon name={STATUS_ICON[props.job.status] ?? STATUS_ICON_UNKNOWN} size={ICON_SIZE_MEDIUM} />
    </span>
  );
}

/** The bar of an open job: filled as far as it is, or a moving stripe while the amount is not
 * known. A waiting job has none. */
function Bar(props: { job: JobInfo }) {
  const percent = () =>
    Math.min(Math.round((props.job.done / props.job.total) * PERCENT_FULL), PERCENT_FULL);
  return (
    <Show when={props.job.status === JOB_STATUS.running}>
      <Show
        when={props.job.total > 0}
        fallback={<div class={cx(styles.track, styles.stripe)} aria-hidden={true} />}
      >
        <div
          class={styles.track}
          role="progressbar"
          aria-valuemin={0}
          aria-valuemax={props.job.total}
          aria-valuenow={props.job.done}
        >
          <div class={styles.fill} style={{ width: `${percent()}%` }} />
        </div>
      </Show>
    </Show>
  );
}

/** The button "Cancel" of an open job. It is always shown and greyed out with the reason when the
 * job cannot be stopped (the principle of the product), or while a stop was asked for. */
function CancelButton(props: { job: JobInfo }) {
  const asked = () => stopAsked(props.job.id);
  const reason = () => {
    if (asked()) {
      return t(I18N_KEYS.JOBS_CANCEL_WHY_STOPPING);
    }
    if (props.job.cancelable) {
      return undefined;
    }
    return t(
      props.job.origin === ORIGIN_MCP
        ? I18N_KEYS.JOBS_CANCEL_WHY_AGENT
        : I18N_KEYS.JOBS_CANCEL_WHY_NONE,
    );
  };
  return (
    <button
      type="button"
      class={styles.action}
      disabled={asked() || !props.job.cancelable}
      title={reason()}
      onClick={() => void cancelJob(props.job.id)}
    >
      {asked() ? t(I18N_KEYS.JOBS_CANCEL_ASKED) : t(I18N_KEYS.JOBS_CANCEL)}
    </button>
  );
}

/** The button "Retry" of a job that ended without a result; greyed out with the reason while the
 * same work runs. */
function RetryButton(props: { job: JobInfo }) {
  const blocked = () => retryBlocked(props.job);
  return (
    <button
      type="button"
      class={styles.action}
      disabled={blocked()}
      title={blocked() ? t(I18N_KEYS.JOBS_RETRY_WHY_RUNNING) : undefined}
      onClick={() => retryJob(props.job)}
    >
      {t(I18N_KEYS.JOBS_RETRY)}
    </button>
  );
}

/** One job of the panel (mock `hintergrund-*`): icon, title with the state, the line with the
 * project, the bar, the elapsed time and the button. */
export function JobRow(props: { job: JobInfo }) {
  const [details, setDetails] = createSignal(false);
  return (
    <li class={styles.row} data-job={props.job.id}>
      <RowIcon job={props.job} />
      <div class={styles.text}>
        <div class={styles.title}>
          <b>{titleOf(props.job)}</b>
          <span class={cx(styles.chip, styles[STATUS_TONE[props.job.status] ?? TONE_UNKNOWN])}>
            {statusText(props.job.status)}
          </span>
        </div>
        <p class={styles.detail}>{detailOf(props.job)}</p>
        <Bar job={props.job} />
        <div class={styles.foot}>
          <span class={styles.meta}>{metaOf(props.job, jobsClock(), currentLanguage())}</span>
          <Show when={isOpen(props.job)}>
            <CancelButton job={props.job} />
          </Show>
          <Show when={hasFailure(props.job)}>
            <DetailsButton open={details()} onToggle={() => setDetails(!details())} />
          </Show>
          <Show when={canRetry(props.job)}>
            <RetryButton job={props.job} />
          </Show>
        </div>
        <Show when={details() && hasFailure(props.job)}>
          <JobFailure job={props.job} />
        </Show>
      </div>
    </li>
  );
}
