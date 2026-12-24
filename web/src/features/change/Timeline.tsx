import { For } from "solid-js";
import { navigate } from "../../app/router";
import { PROJECTS_ROUTE } from "../../app/consts";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { BareButton } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import { moment } from "../scan/moment";
import type { SnapshotEntry } from "../scan/types";
import { changePicked, changeScans } from "./change";
import { SHORT_COMMIT, STEP, type Step } from "./consts";
import styles from "./Timeline.module.css";

/** The snapshots of the selection, oldest first: the base, the ones in between and the target
 * (`null` target is the newest snapshot). The list of the project holds them newest first. */
export function chosenSnapshots(): SnapshotEntry[] {
  const scans = changeScans()?.snapshots ?? [];
  const { base, target, more } = changePicked();
  const wanted = new Set([base, target ?? scans[0]?.scan, ...(more ?? [])]);
  return scans.filter((entry) => wanted.has(entry.scan)).reverse();
}

/** What a snapshot is in the comparison: the base, the target or one in between. */
function stepOf(index: number, count: number): Step {
  if (index === 0) {
    return STEP.base;
  }
  return index === count - 1 ? STEP.target : STEP.between;
}

const STEP_LABEL: Record<Step, MessageKey> = {
  [STEP.base]: I18N_KEYS.CHANGE_VIEW_BASE,
  [STEP.between]: I18N_KEYS.CHANGE_VIEW_KIND_IN_BETWEEN,
  [STEP.target]: I18N_KEYS.CHANGE_VIEW_TARGET,
};

/** One point of the line: the role of the snapshot, its time and the start of its commit. */
function Point(props: { entry: SnapshotEntry; step: Step }) {
  const commit = () => props.entry.commit?.slice(0, SHORT_COMMIT) ?? "";
  return (
    <li class={cx(styles.point, styles[props.step])}>
      <span class={styles.dot} aria-hidden={true} />
      <span class={styles.role}>{t(STEP_LABEL[props.step])}</span>
      <b>{moment(props.entry.created)}</b>
      <span class={styles.commit}>{commit()}</span>
    </li>
  );
}

/** The head of the view when the target is made of several snapshots (ADR 0278, mock 145 c): all
 * chosen snapshots in the order of time, how many there are and what the target is. It replaces the
 * two selectors, which can name only two snapshots. */
export function Timeline() {
  const chosen = () => chosenSnapshots();
  return (
    <div class={styles.timeline}>
      <div class={styles.sum}>
        <b>{t(I18N_KEYS.CHANGE_VIEW_TIMELINE_COUNT, { count: chosen().length })}</b>
        <span class={styles.explain}>
          {t(I18N_KEYS.CHANGE_VIEW_TIMELINE_EXPLAIN, {
            steps: chosen().length - 1,
            newer: chosen().length - 1,
          })}
        </span>
      </div>
      <ol class={styles.line} aria-label={t(I18N_KEYS.CHANGE_VIEW_TIMELINE_LABEL)}>
        <For each={chosen()}>
          {(entry, index) => <Point entry={entry} step={stepOf(index(), chosen().length)} />}
        </For>
      </ol>
      <BareButton
        class={styles.change}
        title={t(I18N_KEYS.CHANGE_VIEW_TIMELINE_CHANGE_HINT)}
        onClick={() => navigate(PROJECTS_ROUTE.path)}
      >
        {t(I18N_KEYS.CHANGE_VIEW_TIMELINE_CHANGE)}
      </BareButton>
    </div>
  );
}
