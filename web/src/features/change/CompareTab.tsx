import { createMemo, For, Show } from "solid-js";
import { currentLanguage, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { SCROLL_KEY_ATTRIBUTE } from "../../shared/navigation/consts";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { cx } from "../../shared/ui/cx";
import { TONE } from "../../shared/ui/consts";
import { Code } from "../../shared/code/Code";
import { Pill } from "../../shared/ui/Pill";
import {
  CAUSE,
  COMPARE_COLUMNS,
  COMPARE_COLUMNS_MANY,
  COMPARE_TABLE_KEY,
  COMPARE_TABLE_KEY_MANY,
  REASON,
  RISK_PILL,
  SCROLL_KEY,
} from "./consts";
import { ChangeFilterBar, FilterEmpty } from "./ChangeFilter";
import { ChangeName } from "./ChangeName";
import { changeKinds, changeScans } from "./change";
import { moment } from "../scan/moment";
import { severalTargets } from "./Timeline";
import { changeFilter, isFiltering, passes } from "./filter";
import { Figure } from "./Figure";
import { Notes } from "./Notes";
import { compareOrder, compareValue, sortCompareBy } from "./order";
import { sortedBy } from "../../shared/table/sort";
import { SortHeads } from "../../shared/table/SortHeads";
import { answerTotal, compareRows, reasonCount, type CompareRow } from "./rows";
import { reasonsText, riskCounts, unreadCount, type RiskCounts } from "./risk";
import type { ChangeAnswer, RiskOut } from "./types";
import parts from "./Parts.module.css";
import styles from "./CompareTab.module.css";

/** The overview of the levels of attention: how many listed symbols are high, medium or routine
 * (ADR 0291), and a note if the usages were not read for some of them. Nothing without levels. */
function RiskOverview(props: { answer: ChangeAnswer }) {
  const counts = () => riskCounts(props.answer);
  const unread = () => unreadCount(props.answer);
  return (
    <Show when={(props.answer.risk ?? []).length > 0}>
      <div class={parts.figures}>
        <For each={Object.entries(RISK_PILL)}>
          {([level, pill]) => (
            <Figure
              label={t(pill.label)}
              value={String(counts()[level as keyof RiskCounts])}
              hint={t(pill.hint)}
            />
          )}
        </For>
      </div>
      <Show when={props.answer.new_finding_checked === false}>
        <p class={parts.plain}>{t(I18N_KEYS.CHANGE_VIEW_RISK_FINDINGS_UNCHECKED)}</p>
      </Show>
      <Show when={unread() > 0}>
        <p class={parts.plain}>{t(I18N_KEYS.CHANGE_VIEW_RISK_UNREAD, { count: unread() })}</p>
      </Show>
    </Show>
  );
}

/** The four figures: new, changed (with the reasons), removed and moved symbols. */
function Figures(props: { answer: ChangeAnswer }) {
  return (
    <div class={parts.figures}>
      <Figure
        label={t(I18N_KEYS.CHANGE_VIEW_CARD_ADDED)}
        value={String(props.answer.added.total)}
        hint={t(I18N_KEYS.CHANGE_VIEW_CARD_ADDED_HINT)}
      />
      <Figure
        label={t(I18N_KEYS.CHANGE_VIEW_CARD_CHANGED)}
        value={String(props.answer.changed.total)}
        hint={t(
          props.answer.changed.is_cut
            ? I18N_KEYS.CHANGE_VIEW_CARD_CHANGED_HINT_CUT
            : I18N_KEYS.CHANGE_VIEW_CARD_CHANGED_HINT,
          {
            signature: reasonCount(props.answer, REASON.signature),
            visibility: reasonCount(props.answer, REASON.visibility),
            content: reasonCount(props.answer, REASON.content),
            shown: props.answer.changed.items.length,
          },
        )}
      />
      <Figure
        label={t(I18N_KEYS.CHANGE_VIEW_CARD_REMOVED)}
        value={String(props.answer.removed.total)}
        hint={t(I18N_KEYS.CHANGE_VIEW_CARD_REMOVED_HINT)}
      />
      <Figure
        label={t(I18N_KEYS.CHANGE_VIEW_CARD_MOVED)}
        value={String(props.answer.moved.total)}
        hint={t(I18N_KEYS.CHANGE_VIEW_CARD_MOVED_HINT)}
      />
    </div>
  );
}

const columns = createTableColumns(
  COMPARE_TABLE_KEY,
  COMPARE_COLUMNS.map((column) => column.id),
);

const columnsMany = createTableColumns(
  COMPARE_TABLE_KEY_MANY,
  COMPARE_COLUMNS_MANY.map((column) => column.id),
);

/** The time of the snapshot a row comes from; nothing for a removed symbol. */
function fromText(snapshot: number | null): string {
  const entry = changeScans()?.snapshots.find((each) => each.snapshot === snapshot);
  return entry === undefined ? "" : moment(entry.created);
}

/** The level of attention of a row and, under it, why: the reasons are also the tooltip. */
function RiskCell(props: { risk: RiskOut | null }) {
  return (
    <Show when={props.risk}>
      {(risk) => (
        <div class={styles.riskBox} title={reasonsText(risk())}>
          <Pill tone={RISK_PILL[risk().level]?.tone ?? TONE.neutral}>
            {t(RISK_PILL[risk().level]?.label ?? I18N_KEYS.CHANGE_VIEW_RISK_ROUTINE)}
          </Pill>
          <span class={styles.why}>{reasonsText(risk())}</span>
        </div>
      )}
    </Show>
  );
}

/** One row of the list: the pills, the snapshot it comes from (several targets only), the name of
 * the symbol, its code and the file. */
function Row(props: { row: CompareRow; withFrom: boolean }) {
  return (
    <tr>
      <td class={styles.risk}>
        <RiskCell risk={props.row.risk} />
      </td>
      <td class={styles.pills}>
        <For each={props.row.pills}>{(pill) => <Pill tone={pill.tone}>{t(pill.label)}</Pill>}</For>
      </td>
      <Show when={props.withFrom}>
        <td class={styles.where}>{fromText(props.row.from)}</td>
      </Show>
      <td class={styles.symbol} title={props.row.name}>
        <ChangeName
          name={props.row.name}
          kind={props.row.kind}
          gone={props.row.facts.cause === CAUSE.removed}
        />
      </td>
      <td class={styles.code}>
        <Show when={props.row.signature}>
          {(signature) => <Code path={props.row.path} text={signature()} class={parts.sig} />}
        </Show>
      </td>
      <td class={styles.where} title={props.row.where}>
        {props.row.where}
      </td>
    </tr>
  );
}

/** The table of the rows, in a box that scrolls: the heads sort it and have the handles for the widths. With
 * several target snapshots it has the column "State from" and its own widths. */
function RowsTable(props: { rows: readonly CompareRow[] }) {
  const many = severalTargets;
  return (
    <div class={styles.scroll} {...{ [SCROLL_KEY_ATTRIBUTE]: SCROLL_KEY.compare }}>
      <Show when={many()} fallback={<Rows rows={props.rows} columns={columns} />}>
        <Rows rows={props.rows} columns={columnsMany} heads={COMPARE_COLUMNS_MANY} withFrom />
      </Show>
    </div>
  );
}

function Rows(props: {
  rows: readonly CompareRow[];
  columns: typeof columns;
  heads?: readonly { id: string; label: MessageKey; number?: boolean }[];
  withFrom?: boolean;
}) {
  return (
    <table
      class={parts.table}
      {...props.columns.attrs()}
      aria-label={t(I18N_KEYS.CHANGE_VIEW_LIST_LABEL)}
    >
      <ColumnWidths columns={props.columns} />
      <thead>
        <SortHeads
          columns={props.columns}
          heads={props.heads ?? COMPARE_COLUMNS}
          sort={compareOrder()}
          onSort={sortCompareBy}
        />
      </thead>
      <tbody>
        <For each={props.rows}>{(row) => <Row row={row} withFrom={props.withFrom === true} />}</For>
      </tbody>
    </table>
  );
}

/** The filter row and the rows that pass it, in a box that scrolls on its own. */
function SymbolList(props: { answer: ChangeAnswer }) {
  const rows = createMemo(() => compareRows(props.answer));
  const visible = createMemo(() =>
    sortedBy(
      rows().filter((row) => passes(row.facts, changeFilter(), false)),
      compareOrder(),
      compareValue,
      currentLanguage(),
    ),
  );
  return (
    <div class={cx(parts.card, styles.list)}>
      <ChangeFilterBar
        kinds={changeKinds()}
        withOpen={false}
        withRisk
        count={{
          shown: visible().length,
          listed: rows().length,
          total: answerTotal(props.answer),
        }}
      />
      <Show when={visible().length > 0} fallback={<FilterEmpty />}>
        <RowsTable rows={visible()} />
      </Show>
      <Notes answer={props.answer} />
    </div>
  );
}

/** The view "Comparison" (mock 29): the figures and the list of the symbols. The
 * list scrolls in its own box, so the page keeps its height. */
export function CompareTab(props: { answer: ChangeAnswer | null }) {
  return (
    <>
      <Show when={props.answer}>
        {(answer) => (
          <>
            <Figures answer={answer()} />
            <RiskOverview answer={answer()} />
            <Show
              when={compareRows(answer()).length > 0 || isFiltering(changeFilter(), false, true)}
              fallback={
                <>
                  <p class={parts.plain}>
                    {t(
                      answer().base.snapshot === answer().target.snapshot
                        ? I18N_KEYS.CHANGE_VIEW_SAME
                        : I18N_KEYS.CHANGE_VIEW_NONE,
                    )}
                  </p>
                  <Notes answer={answer()} />
                </>
              }
            >
              <SymbolList answer={answer()} />
            </Show>
            <p class={parts.plain}>{t(I18N_KEYS.CHANGE_VIEW_COMPARE_NOTE)}</p>
          </>
        )}
      </Show>
    </>
  );
}
