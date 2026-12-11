import { createEffect, For, on, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { TONE } from "../../shared/ui/consts";
import { cx } from "../../shared/ui/cx";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import { Code } from "../../shared/code/Code";
import { Pill } from "../../shared/ui/Pill";
import { CERTAINTY } from "../../shared/certainty/consts";
import { CertaintyFilter, PreliminaryChip } from "../../shared/certainty/CertaintyFilter";
import { byCertainty, certaintyCounts, hiddenByFilter } from "../../shared/certainty/filter";
import { moment } from "../scan/moment";
import type { ScanEntry } from "../scan/types";
import { ChangeName } from "./ChangeName";
import { lineToMark } from "./jump";
import {
  CAUSE,
  OPEN_FILTER,
  CAUSE_MOVED,
  CONFIDENCE,
  COLUMN_JOIN,
  LINE_SEPARATOR,
  REASON,
  SIGN,
  STATUS,
  TIMES_SIGN,
} from "./consts";
import { changeCertainty, changeOnlyOpen, setChangeCertainty, showOnlyOpen } from "./change";
import {
  bridgedUses,
  diffLines,
  groupUsages,
  openBridged,
  type DiffLine,
  type UsageGroup,
  type UsageLine,
} from "./rows";
import type { BridgedUsageOut, ImpactRow, SymbolImpactOut, UsageOut } from "./types";
import parts from "./Parts.module.css";
import styles from "./UsagesPanel.module.css";

/** The heading over the lines of a change: what kind of change the selected symbol has. */
function headingOf(row: ImpactRow) {
  if (row.cause === CAUSE.removed) {
    return I18N_KEYS.CHANGE_VIEW_DETAIL_REMOVED;
  }
  if (row.cause === CAUSE.added) {
    return I18N_KEYS.CHANGE_VIEW_DETAIL_ADDED;
  }
  if (row.reasons.includes(REASON.signature)) {
    return I18N_KEYS.CHANGE_VIEW_DETAIL_SIGNATURE;
  }
  if (row.reasons.includes(REASON.visibility)) {
    return I18N_KEYS.CHANGE_VIEW_DETAIL_VISIBILITY;
  }
  return row.cause === CAUSE_MOVED
    ? I18N_KEYS.CHANGE_VIEW_DETAIL_MOVED
    : I18N_KEYS.CHANGE_VIEW_DETAIL_CONTENT;
}

/** Whether the row changed in its content alone: the lines have nothing to show then. */
function isContentOnly(row: ImpactRow): boolean {
  return row.cause === CAUSE.changed && diffLines(row).length === 0;
}

/** The old and the new signature as lines with a sign, in the colours of removed and new. The code
 * has the syntax colours of its language, and the indentation and the line breaks stay. */
function Lines(props: { lines: DiffLine[] }) {
  return (
    <div class={styles.code}>
      <For each={props.lines}>
        {(line) => (
          <div class={cx(styles.line, line.sign === SIGN.before ? styles.before : styles.after)}>
            <span class={styles.sign} aria-hidden="true">
              {line.sign}
            </span>
            <Code path={line.path} text={line.text} class={styles.text} />
          </div>
        )}
      </For>
    </div>
  );
}

/** The cell with the symbol that holds a usage, and how often the line uses the symbol. */
function Holder(props: { row: UsageLine }) {
  const usage = () => props.row.usage;
  return (
    <span class={styles.holder} title={`${usage().path}${LINE_SEPARATOR}${usage().line}`}>
      <ChangeName
        name={usage().from.qualified_name}
        kind={usage().from.kind}
        lineInHolder={lineToMark(usage())}
      />
      <Show when={props.row.count > 1}>
        <Pill
          tone={TONE.neutral}
          title={t(I18N_KEYS.CHANGE_VIEW_TIMES_TITLE, {
            count: props.row.count,
            columns: props.row.columns.join(COLUMN_JOIN),
          })}
        >
          {`${TIMES_SIGN}${props.row.count}`}
        </Pill>
      </Show>
    </span>
  );
}

/** One row of usages: its line, the symbol that holds it, how often the line uses the symbol, how
 * sure the index is and whether the change adapted it. */
function Usage(props: { row: UsageLine }) {
  const usage = () => props.row.usage;
  const adapted = () => usage().status === STATUS.adapted;
  return (
    <div class={styles.usage}>
      <span class={styles.line}>{usage().line}</span>
      <Holder row={props.row} />
      <Pill tone={usage().confidence === CONFIDENCE.certain ? TONE.neutral : TONE.warn}>
        {t(
          usage().confidence === CONFIDENCE.certain
            ? I18N_KEYS.CHANGE_VIEW_CONFIDENCE_CERTAIN
            : I18N_KEYS.CHANGE_VIEW_CONFIDENCE_PROBABLE,
        )}
      </Pill>
      <Pill tone={adapted() ? TONE.good : TONE.bad}>
        {t(
          adapted()
            ? I18N_KEYS.CHANGE_VIEW_STATUS_ADAPTED
            : I18N_KEYS.CHANGE_VIEW_STATUS_NOT_TOUCHED,
        )}
      </Pill>
    </div>
  );
}

/** One use over a bridge rule: the symbol of the other language, the rule and the contract that
 * link it, and whether the change adapted it. No line and no confidence: the project declared it. */
function BridgedUse(props: { use: BridgedUsageOut }) {
  const adapted = () => props.use.status === STATUS.adapted;
  return (
    <div class={styles.usage}>
      <span class={styles.line}>{props.use.rule}</span>
      <span class={styles.holder} title={props.use.path}>
        <ChangeName name={props.use.from.qualified_name} kind={props.use.from.kind} />
      </span>
      <Pill tone={TONE.accent} title={props.use.contract}>
        {t(I18N_KEYS.CHANGE_VIEW_BRIDGE_PILL)}
      </Pill>
      <Pill tone={adapted() ? TONE.good : TONE.bad}>
        {t(
          adapted()
            ? I18N_KEYS.CHANGE_VIEW_STATUS_ADAPTED
            : I18N_KEYS.CHANGE_VIEW_STATUS_NOT_TOUCHED,
        )}
      </Pill>
    </div>
  );
}

/** The uses over bridge rules under the usages of the scan: counted apart, as declared places. */
function Bridged(props: { impact: SymbolImpactOut }) {
  const uses = () => bridgedUses(props.impact, changeOnlyOpen());
  const total = () => props.impact.bridged?.total ?? 0;
  return (
    <Show when={total() > 0}>
      <div class={styles.summary}>
        <b>{t(I18N_KEYS.CHANGE_VIEW_BRIDGE_COUNT, { count: total() })}</b>
        <Pill tone={openBridged(props.impact) > 0 ? TONE.warn : TONE.good}>
          {t(I18N_KEYS.CHANGE_VIEW_BRIDGE_OPEN, { count: openBridged(props.impact) })}
        </Pill>
      </div>
      <p class={styles.hint}>{t(I18N_KEYS.CHANGE_VIEW_BRIDGE_HINT)}</p>
      <For each={uses()}>{(use) => <BridgedUse use={use} />}</For>
      <Show when={props.impact.bridged?.is_cut}>
        <p class={styles.cut}>
          {t(I18N_KEYS.CHANGE_VIEW_USAGES_CUT, {
            shown: props.impact.bridged?.items.length ?? 0,
            total: total(),
          })}
        </p>
      </Show>
    </Show>
  );
}

/** The usages of one file, under a head that says how many are still open. */
function Group(props: UsageGroup) {
  return (
    <div role="group" aria-label={props.path}>
      <div class={styles.groupHead}>
        {props.path}
        <Pill tone={props.open > 0 ? TONE.bad : TONE.good}>
          {props.open > 0
            ? t(I18N_KEYS.CHANGE_VIEW_GROUP_OPEN, { count: props.open })
            : t(I18N_KEYS.CHANGE_VIEW_GROUP_ADAPTED)}
        </Pill>
      </div>
      <For each={props.lines}>{(row) => <Usage row={row} />}</For>
    </div>
  );
}

/** The two buttons that switch the list between the places still open and all. */
function Filter(props: { open: number; all: number }) {
  return (
    <ToggleGroup
      label={t(I18N_KEYS.CHANGE_VIEW_FILTER_LABEL)}
      options={[
        { id: OPEN_FILTER.open, text: t(I18N_KEYS.CHANGE_VIEW_FILTER_OPEN, { count: props.open }) },
        { id: OPEN_FILTER.all, text: t(I18N_KEYS.CHANGE_VIEW_FILTER_ALL, { count: props.all }) },
      ]}
      value={changeOnlyOpen() ? OPEN_FILTER.open : OPEN_FILTER.all}
      onChange={(id) => showOnlyOpen(id === OPEN_FILTER.open)}
    />
  );
}

/** The usages that level 2 did not verify have no mark in an answer of an older version; they count
 * as not verified. */
function verifiable(items: UsageOut[]): (UsageOut & { verified: boolean })[] {
  return items.map((usage) => ({ ...usage, verified: usage.verified ?? false }));
}

/** The second line of the head: the certainty filter and how much of the list level 2 did not
 * verify. A new symbol starts at "all" (ADR 0171). */
function Certainty(props: { impact: SymbolImpactOut }) {
  createEffect(
    on(
      () => props.impact.symbol.id,
      () => setChangeCertainty(CERTAINTY.all),
      { defer: true },
    ),
  );
  const counts = () => certaintyCounts(verifiable(props.impact.usages.items));
  return (
    <div class={styles.summary}>
      <CertaintyFilter counts={counts()} value={changeCertainty()} onChange={setChangeCertainty} />
      <PreliminaryChip counts={counts()} title={t(I18N_KEYS.CHANGE_VIEW_CERTAINTY_TIP)} />
    </div>
  );
}

/** The count of the usages, how sure they are, the filters and the usages grouped by file. */
function Usages(props: { impact: SymbolImpactOut }) {
  const items = () => props.impact.usages.items;
  const certain = () => items().filter((usage) => usage.confidence === CONFIDENCE.certain).length;
  const shown = () => byCertainty(verifiable(items()), changeCertainty());
  const groups = () => groupUsages(shown(), changeOnlyOpen());
  const hidden = () => hiddenByFilter(certaintyCounts(verifiable(items())), changeCertainty());
  return (
    <>
      <div class={styles.summary}>
        <b>{t(I18N_KEYS.CHANGE_VIEW_USAGES_COUNT, { count: props.impact.usages.total })}</b>
        <Pill>{t(I18N_KEYS.CHANGE_VIEW_USAGES_CERTAIN, { count: certain() })}</Pill>
        <Pill tone={TONE.warn}>
          {t(I18N_KEYS.CHANGE_VIEW_USAGES_PROBABLE, { count: items().length - certain() })}
        </Pill>
        <span class={parts.spacer} />
        <Filter
          open={props.impact.not_touched + openBridged(props.impact)}
          all={items().length + (props.impact.bridged?.items.length ?? 0)}
        />
      </div>
      <Certainty impact={props.impact} />
      <For each={groups()}>{(group) => <Group {...group} />}</For>
      <Show when={groups().length === 0}>
        <p class={styles.hint}>{t(hidden() ?? I18N_KEYS.CHANGE_VIEW_USAGES_ALL_ADAPTED)}</p>
      </Show>
      <Show when={props.impact.usages.is_cut}>
        <p class={styles.cut}>
          {t(I18N_KEYS.CHANGE_VIEW_USAGES_CUT, {
            shown: items().length,
            total: props.impact.usages.total,
          })}
        </p>
      </Show>
      <Bridged impact={props.impact} />
    </>
  );
}

/** The panel on the right of the impact: what changed in the selected symbol and the usages the
 * change can break, with the checklist of the places that were not touched (mock erw-auswirkung). */
export function UsagesPanel(props: { row: ImpactRow; base: ScanEntry }) {
  return (
    <section
      class={cx(parts.card, styles.panel)}
      aria-label={t(I18N_KEYS.CHANGE_VIEW_DETAIL_LABEL)}
    >
      <div class={styles.top}>
        <span class={parts.figureLabel}>{t(headingOf(props.row))}</span>
        <Lines lines={diffLines(props.row)} />
        <Show when={isContentOnly(props.row)}>
          <p class={styles.hint}>{t(I18N_KEYS.CHANGE_VIEW_DETAIL_CONTENT_HINT)}</p>
        </Show>
        <Show when={props.row.narrowed}>
          <p class={styles.hint}>{t(I18N_KEYS.CHANGE_VIEW_DETAIL_NARROWED)}</p>
        </Show>
      </div>
      <Show
        when={props.row.impact}
        fallback={<p class={styles.hint}>{t(I18N_KEYS.CHANGE_VIEW_DETAIL_NO_CHECKLIST)}</p>}
      >
        {(impact) => <Usages impact={impact()} />}
      </Show>
      <div class={parts.notes}>
        <p class={styles.footer}>{t(I18N_KEYS.CHANGE_VIEW_CHECKLIST_NOTE)}</p>
        <p class={styles.footer}>
          {t(I18N_KEYS.CHANGE_VIEW_LINES_NOTE, { time: moment(props.base.created) })}
        </p>
        <p class={styles.footer}>{t(I18N_KEYS.COMPARE_DIRECT_ONLY_NOTE)}</p>
      </div>
    </section>
  );
}
