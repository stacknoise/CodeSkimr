import { For, Show } from "solid-js";
import { navigate } from "../../app/router";
import { PROJECTS_ROUTE } from "../../app/consts";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { BareButton } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import { moment } from "../scan/moment";
import type { SnapshotEntry } from "../scan/types";
import { changePicked, changeScans, changeTab } from "./change";
import { flagged, releaseOf } from "./releaseChoice";
import { changeFilter, patchFilter } from "./filter";
import { BASE_AND_TARGET, SHORT_COMMIT, STEP, TAB, type Step } from "./consts";
import styles from "./Timeline.module.css";

/** The snapshots of the selection, oldest first: the base, the ones in between and the target
 * (`null` target is the newest snapshot). The list of the project holds them newest first. */
export function chosenSnapshots(): SnapshotEntry[] {
  const scans = changeScans()?.snapshots ?? [];
  const { base, target, more } = changePicked();
  const wanted = new Set([base, target ?? scans[0]?.scan, ...(more ?? [])]);
  return scans.filter((entry) => wanted.has(entry.scan)).reverse();
}

/** Whether the target is made of several snapshots: the head shows the timeline then. A chosen
 * snapshot that is no longer in the list (deleted) leaves two: the selectors again. */
export function severalTargets(): boolean {
  return (changePicked().more ?? []).length > 0 && chosenSnapshots().length > BASE_AND_TARGET;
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

/** The text of a point: its role, its time and the start of its commit. */
function PointText(props: { entry: SnapshotEntry; step: Step }) {
  const commit = () => props.entry.commit?.slice(0, SHORT_COMMIT) ?? "";
  const release = () => releaseOf(props.entry);
  return (
    <>
      <span
        class={cx(styles.dot, release() && styles.release)}
        title={release() ? flagged(release()?.name ?? "") : undefined}
        aria-hidden={true}
      />
      <span class={styles.role}>{t(STEP_LABEL[props.step])}</span>
      <Show when={release()}>{(found) => <b class={styles.name}>{flagged(found().name)}</b>}</Show>
      <b>{moment(props.entry.created)}</b>
      <span class={styles.commit}>{commit()}</span>
    </>
  );
}

/** A point other than the base is a switch: it keeps the list to the symbols whose target state
 * comes from that snapshot (`only_from`); the tab Metrics has no such filter. */
function PickPoint(props: { entry: SnapshotEntry; step: Step }) {
  const pressed = () => changeFilter().from === props.entry.snapshot;
  const off = () => changeTab() === TAB.metrics;
  return (
    <BareButton
      class={styles.pick}
      aria-pressed={pressed()}
      disabled={off()}
      title={t(
        off()
          ? I18N_KEYS.CHANGE_VIEW_TIMELINE_POINT_OFF
          : I18N_KEYS.CHANGE_VIEW_TIMELINE_POINT_HINT,
      )}
      onClick={() => patchFilter({ from: pressed() ? null : props.entry.snapshot })}
    >
      <PointText entry={props.entry} step={props.step} />
    </BareButton>
  );
}

/** One point of the line. */
function Point(props: { entry: SnapshotEntry; step: Step }) {
  return (
    <li class={cx(styles.point, styles[props.step])}>
      {props.step === STEP.base ? (
        <PointText entry={props.entry} step={props.step} />
      ) : (
        <PickPoint entry={props.entry} step={props.step} />
      )}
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
