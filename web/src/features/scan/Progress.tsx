import { Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { count, seconds } from "../projects/format";
import { statusInfo } from "../status/status";
import { PERCENT_SIGN, PROGRESS_MAX, PROGRESS_MIN, STAGE_TEXT, STAGES, STATE } from "./consts";
import { lastEventAt } from "./events";
import {
  checkedOnly,
  currentStage,
  files,
  filesPerSecond,
  joinedLate,
  secondsLeft,
  stepPercent,
} from "./run";
import type { Run } from "./types";
import styles from "./Progress.module.css";

function Metric(props: { value: string; label: string }) {
  return (
    <div>
      <div class={styles.value}>{props.value}</div>
      <div class={styles.label}>{props.label}</div>
    </div>
  );
}

function rate(value: number | null): string {
  return value === null
    ? t(I18N_KEYS.SCAN_UNAVAILABLE)
    : count(Math.round(value), currentLanguage());
}

/** The caption under the percentage: files done and the time left, as far as measured. */
function caption(run: Run): string {
  const known = files(run);
  if (known === null) {
    return t(joinedLate(run) ? I18N_KEYS.SCAN_JOINED_LATE : I18N_KEYS.SCAN_PENDING);
  }
  const language = currentLanguage();
  const checked = checkedOnly(run);
  if (checked !== null) {
    return t(I18N_KEYS.SCAN_FILES_UNCHANGED, { checked: count(checked, language) });
  }
  const counts = { done: count(known.done, language), total: count(known.total, language) };
  const left = secondsLeft(run, lastEventAt());
  return left === null
    ? t(I18N_KEYS.SCAN_FILES_DONE, counts)
    : t(I18N_KEYS.SCAN_PROGRESS, { ...counts, remaining: seconds(left, language) });
}

/** The memory and the cores are those of this program; a scan of another program uses its own,
 * which this screen does not see. */
function Memory(props: { measured: boolean }) {
  return (
    <Metric
      value={
        !props.measured || statusInfo()?.memory_mb == null
          ? t(I18N_KEYS.SCAN_UNAVAILABLE)
          : t(I18N_KEYS.SCAN_MEMORY_VALUE, { mb: statusInfo()?.memory_mb ?? 0 })
      }
      label={t(I18N_KEYS.SCAN_METRIC_MEMORY)}
    />
  );
}

/** The threads of the analyze stage while a scan runs (never more than there are files to
 * analyse); none is active once the scan is over. */
function Cores(props: { run: Run; measured: boolean }) {
  const active = () => {
    const workers = statusInfo()?.workers;
    if (!props.measured || workers == null) {
      return null;
    }
    if (props.run.state !== STATE.running) {
      return 0;
    }
    const total = files(props.run)?.total;
    return total === undefined ? workers : Math.min(workers, total);
  };
  return (
    <Metric
      value={
        active() === null ? t(I18N_KEYS.SCAN_UNAVAILABLE) : count(active() ?? 0, currentLanguage())
      }
      label={t(I18N_KEYS.SCAN_METRIC_CORES)}
    />
  );
}

/** "Step 3 of 6: Parse": the step the percentage belongs to; nothing before the first report. */
function stepName(run: Run): string | null {
  const stage = currentStage(run);
  if (stage === undefined) {
    return null;
  }
  return t(I18N_KEYS.SCAN_PROGRESS_STEP, {
    number: STAGES.indexOf(stage) + 1,
    of: STAGES.length,
    name: t(STAGE_TEXT[stage].name),
  });
}

/** The bar under the percentage: the share of the current step. */
function Bar(props: { run: Run }) {
  return (
    <div
      class={styles.track}
      role="progressbar"
      aria-label={t(I18N_KEYS.SCAN_PROGRESS_LABEL)}
      aria-valuemin={PROGRESS_MIN}
      aria-valuemax={PROGRESS_MAX}
      aria-valuenow={stepPercent(props.run)}
    >
      <div class={styles.fill} style={{ width: stepPercent(props.run) + PERCENT_SIGN }} />
    </div>
  );
}

/** Percentage, progress bar and the measured rates of the scan (mock 5, top card). The lines per
 * second are known only once a full scan is over. */
export function Progress(props: {
  run: Run;
  linesPerSecond: number | null;
  /** Whether the memory and the cores are those of the scan (it runs in this program). */
  measured?: boolean;
}) {
  const now = lastEventAt;
  return (
    <div class={styles.card}>
      <div class={styles.head}>
        <span class={styles.percent}>
          {stepPercent(props.run)} {PERCENT_SIGN}
        </span>
        <Show when={stepName(props.run)}>
          {(name) => <span class={styles.step}>{name()}</span>}
        </Show>
        <span class={styles.caption}>{caption(props.run)}</span>
      </div>
      <Bar run={props.run} />
      <div class={styles.metrics}>
        <Metric
          value={rate(filesPerSecond(props.run, now()))}
          label={t(I18N_KEYS.SCAN_METRIC_FILES_PER_SECOND)}
        />
        <Metric
          value={rate(props.linesPerSecond)}
          label={t(I18N_KEYS.SCAN_METRIC_LINES_PER_SECOND)}
        />
        <Cores run={props.run} measured={props.measured !== false} />
        <Memory measured={props.measured !== false} />
      </div>
    </div>
  );
}
