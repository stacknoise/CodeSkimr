import { ARIA_ROLE } from "../../shared/ui/consts";
// explorer-jump: the explorer itself
import { For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { MessageKey } from "../../shared/i18n/i18n";
import { cx } from "../../shared/ui/cx";
import { createTableColumns, type TableColumns } from "../../shared/table/columns";
import { SortableTh } from "../../shared/table/SortableTh";
import { ColumnWidths, ResizableTh } from "../../shared/table/ResizableHead";
import { showUsages } from "../../shared/navigation/navigation";
import { showAnnotationText } from "../annotations/flags";
import { InlineText, ShowTextSwitch } from "../annotations/InlineText";
import { targetKey } from "../annotations/join";
import { CounterChips, CriticalLabel } from "../annotations/Marks";
import { annotationsAvailable, annotationTexts, countersFor } from "../annotations/store";
import {
  CC_METRIC,
  CHIP,
  COLUMN_COUNT,
  GIT_COLUMN_COUNT,
  GIT_KEY,
  GIT_SORT_COLUMN,
  MEMBER_COLUMNS,
  MEMBER_COLUMNS_WITH_GIT,
  MEMBER_COLUMNS_WITH_NOTES,
  MEMBER_COLUMNS_WITH_NOTES_AND_GIT,
  TREND_BAR_VAR,
  TREND_JOIN,
  MEMBER_TABLE_KEY,
  NOTES_COLUMN,
  MISSING,
  SORT_COLUMN,
  SORT_DIRECTION,
  SORT_MARK,
  type SortColumn,
  TRUE,
  type ChipId,
} from "./consts";
import {
  currentMember,
  explorerPlace,
  memberChip,
  memberSort,
  setMemberChip,
  setMemberSort,
} from "./explorer";
import { memberTarget } from "./annotate";
import { lineRange, metricValue } from "./format";
import { KindBadge } from "./KindBadge";
import { createMemberHistory, type ActivityById, type MemberActivity } from "./memberHistory";
import { tipFor } from "./metrics";
import { pressColumn, tableRows } from "./memberSort";
import { ratingClass } from "./ratingClass";
import { ago } from "../projects/format";
import { Code } from "../../shared/code/Code";
import { BareButton } from "../../shared/ui/Button";
import type { MemberRow, SymbolInfo, Thresholds } from "./types";
import styles from "./MemberTable.module.css";

const CHIPS: { id: ChipId; label: MessageKey }[] = [
  { id: CHIP.all, label: I18N_KEYS.EXPLORER_FILTER_ALL },
  { id: CHIP.properties, label: I18N_KEYS.EXPLORER_FILTER_PROPERTIES },
  { id: CHIP.methods, label: I18N_KEYS.EXPLORER_FILTER_METHODS },
  { id: CHIP.public, label: I18N_KEYS.EXPLORER_FILTER_PUBLIC_ONLY },
];

function lines(row: MemberRow): string {
  return lineRange(row.first_line, row.last_line);
}

/** The cells of a member row that carry the annotations: the label "Critical" after the name
 * (variant B has no shield here) and the counters. */
function Notes(props: { row: MemberRow }) {
  const counters = () => countersFor(memberTarget(props.row));
  return (
    <td class={styles.notes}>
      <CounterChips counters={counters()} />
    </td>
  );
}

/** The text of the notes and tasks of a member, under its row, while the switch is on. */
function Under(props: { row: MemberRow; git: boolean }) {
  const items = () => annotationTexts().get(targetKey(props.row.kind, props.row.qualified_name));
  return (
    <Show when={showAnnotationText() && items()?.length}>
      <tr>
        <td
          class={styles.inline}
          colSpan={
            (annotationsAvailable() === false ? COLUMN_COUNT - 1 : COLUMN_COUNT) +
            (props.git ? GIT_COLUMN_COUNT : 0)
          }
        >
          <InlineText items={items() ?? []} />
        </td>
      </tr>
    </Show>
  );
}

/** The cell of the name: the button that selects the member and, for a critical one, the label. */
function NameCell(props: { row: MemberRow; critical: boolean; onPick: (row: MemberRow) => void }) {
  const row = () => props.row;
  return (
    <td class={styles.name}>
      <BareButton
        class={styles.pick}
        aria-current={currentMember() === row().id ? TRUE : undefined}
        onClick={() => props.onPick(row())}
      >
        <KindBadge kind={row().kind} /> <span class={styles.pickName}>{row().name}</span>
      </BareButton>
      <Show when={props.critical}>
        <span class={styles.label}>
          <CriticalLabel />
        </span>
      </Show>
    </td>
  );
}

/** The cells with the measures of a member: access, complexity, usages and lines. */
function MeasureCells(props: { row: MemberRow }) {
  const row = () => props.row;
  return (
    <>
      <td class={styles.access}>{row().visibility ?? MISSING}</td>
      <td class={cx(styles.number, ratingClass(row().complexity_rating, styles))}>
        {metricValue(row().complexity ?? undefined, currentLanguage())}
      </td>
      <td class={styles.number}>
        <BareButton
          class={styles.uses}
          title={t(I18N_KEYS.EXPLORER_USES_OPEN)}
          onClick={() => showUsages(row().id, explorerPlace())}
        >
          {metricValue(row().usages, currentLanguage())}
        </BareButton>
      </td>
      <td class={styles.number}>{lines(row())}</td>
    </>
  );
}

/** The bars of the changes of the last 12 months, the oldest at the left; a month without a change
 * is a thin line. The height is set through a custom property, the numbers are in the label. */
function Trend(props: { months: readonly number[] }) {
  const most = () => Math.max(1, ...props.months);
  return (
    <span
      class={styles.trend}
      role="img"
      aria-label={t(I18N_KEYS.EXPLORER_TREND_LABEL, { months: props.months.join(TREND_JOIN) })}
    >
      <For each={props.months}>
        {(changes) => (
          <span
            class={cx(styles.trendBar, changes === 0 && styles.none)}
            style={{ [TREND_BAR_VAR]: String(changes / most()) }}
          />
        )}
      </For>
    </span>
  );
}

/** The three cells of the Git history of a member: when it changed last, how often in 12 months
 * and the trend. A member the history knows nothing of shows the dash. */
function GitCells(props: { activity: MemberActivity | undefined }) {
  return (
    <>
      <td class={styles.number}>
        {props.activity?.last == null
          ? MISSING
          : ago(props.activity.last, Date.now(), currentLanguage())}
      </td>
      <td class={styles.number}>
        {props.activity === undefined
          ? MISSING
          : metricValue(props.activity.changes, currentLanguage())}
      </td>
      <td>
        <Show when={props.activity} fallback={MISSING}>
          {(found) => <Trend months={found().months} />}
        </Show>
      </td>
      <td class={styles.author}>
        {props.activity?.author?.author == null
          ? MISSING
          : t(I18N_KEYS.EXPLORER_GIT_AUTHOR_SHARE, {
              name: props.activity.author.author,
              share: props.activity.author.share,
            })}
      </td>
    </>
  );
}

function Row(props: {
  row: MemberRow;
  path: string;
  activity: ActivityById | null;
  onPick: (row: MemberRow) => void;
}) {
  const row = () => props.row;
  const critical = () => countersFor(memberTarget(row()))?.critical ?? false;
  return (
    <>
      <tr
        class={cx(
          styles.row,
          currentMember() === row().id && styles.selected,
          critical() && styles.critical,
        )}
      >
        <NameCell row={row()} critical={critical()} onPick={props.onPick} />
        <Show when={annotationsAvailable() !== false}>
          <Notes row={row()} />
        </Show>
        <td class={styles.signature}>
          <Show when={row().signature} fallback={MISSING}>
            {(signature) => <Code path={props.path} text={signature()} />}
          </Show>
        </td>
        <MeasureCells row={row()} />
        <Show when={props.activity}>
          {(found) => <GitCells activity={found().get(row().id)} />}
        </Show>
      </tr>
      <Under row={row()} git={props.activity !== null} />
    </>
  );
}

function Chips(props: { chip: ChipId; onChip: (chip: ChipId) => void }) {
  return (
    <div class={styles.chips}>
      <For each={CHIPS}>
        {(item) => (
          <BareButton
            class={cx(styles.chip, props.chip === item.id && styles.on)}
            aria-pressed={props.chip === item.id}
            onClick={() => props.onChip(item.id)}
          >
            {t(item.label)}
          </BareButton>
        )}
      </For>
    </div>
  );
}

const plainColumns = createTableColumns(MEMBER_TABLE_KEY, MEMBER_COLUMNS);
const noteColumns = createTableColumns(MEMBER_TABLE_KEY + NOTES_COLUMN, MEMBER_COLUMNS_WITH_NOTES);
const plainGitColumns = createTableColumns(MEMBER_TABLE_KEY + GIT_KEY, MEMBER_COLUMNS_WITH_GIT);
const noteGitColumns = createTableColumns(
  MEMBER_TABLE_KEY + NOTES_COLUMN + GIT_KEY,
  MEMBER_COLUMNS_WITH_NOTES_AND_GIT,
);
/** The widths of the columns: the notes column is there only while the annotations are, the
 * columns of the history only while the project reads its Git history. */
function columnsFor(git: boolean) {
  if (git) {
    return annotationsAvailable() === false ? plainGitColumns : noteGitColumns;
  }
  return annotationsAvailable() === false ? plainColumns : noteColumns;
}

/** The head of a column that sorts the table when it is pressed. */
function SortHead(props: {
  columns: TableColumns;
  column: SortColumn;
  label: MessageKey;
  number?: boolean;
  tip?: string;
}) {
  const current = () => memberSort();
  return (
    <SortableTh
      columns={props.columns}
      id={props.column}
      label={t(props.label)}
      class={props.number ? styles.number : undefined}
      title={props.tip}
      direction={current()?.column === props.column ? current()?.direction : undefined}
      onPress={() => setMemberSort(pressColumn(current(), props.column))}
    />
  );
}

/** The heads of the columns that the Git history adds. */
function GitHeads(props: { columns: TableColumns }) {
  return (
    <>
      <SortHead
        columns={props.columns}
        column={GIT_SORT_COLUMN.changed}
        label={I18N_KEYS.EXPLORER_COLUMN_CHANGED}
        tip={t(I18N_KEYS.EXPLORER_COLUMN_CHANGED_TIP)}
        number
      />
      <SortHead
        columns={props.columns}
        column={GIT_SORT_COLUMN.changes}
        label={I18N_KEYS.EXPLORER_COLUMN_CHANGES}
        tip={t(I18N_KEYS.EXPLORER_COLUMN_CHANGES_TIP)}
        number
      />
      <SortHead
        columns={props.columns}
        column={GIT_SORT_COLUMN.trend}
        label={I18N_KEYS.EXPLORER_COLUMN_TREND}
        tip={t(I18N_KEYS.EXPLORER_COLUMN_TREND_TIP)}
      />
      <SortHead
        columns={props.columns}
        column={GIT_SORT_COLUMN.author}
        label={I18N_KEYS.EXPLORER_COLUMN_AUTHOR}
        tip={t(I18N_KEYS.EXPLORER_COLUMN_AUTHOR_TIP)}
      />
    </>
  );
}

/** The heads of the columns of measures: complexity, usages and lines. */
function MeasureHeads(props: { columns: TableColumns; thresholds: Thresholds | null }) {
  return (
    <>
      <SortHead
        columns={props.columns}
        column={SORT_COLUMN.complexity}
        label={I18N_KEYS.EXPLORER_COLUMN_COMPLEXITY}
        tip={tipFor(CC_METRIC, I18N_KEYS.EXPLORER_COLUMN_COMPLEXITY_TIP, props.thresholds)}
        number
      />
      <SortHead
        columns={props.columns}
        column={SORT_COLUMN.usages}
        label={I18N_KEYS.EXPLORER_COLUMN_USES}
        tip={t(I18N_KEYS.EXPLORER_COLUMN_USES_TIP)}
        number
      />
      <SortHead
        columns={props.columns}
        column={SORT_COLUMN.lines}
        label={I18N_KEYS.EXPLORER_COLUMN_LINES}
        number
      />
    </>
  );
}

function Head(props: { thresholds: Thresholds | null; git: boolean }) {
  const cols = () => columnsFor(props.git);
  return (
    <thead>
      <tr>
        <SortHead
          columns={cols()}
          column={SORT_COLUMN.name}
          label={I18N_KEYS.EXPLORER_COLUMN_NAME}
        />
        <Show when={annotationsAvailable() !== false}>
          <ResizableTh columns={cols()} id={NOTES_COLUMN} name={t(I18N_KEYS.ANNOTATIONS_COLUMN)}>
            {t(I18N_KEYS.ANNOTATIONS_COLUMN)}
          </ResizableTh>
        </Show>
        <SortHead
          columns={cols()}
          column={SORT_COLUMN.signature}
          label={I18N_KEYS.EXPLORER_COLUMN_SIGNATURE}
        />
        <SortHead
          columns={cols()}
          column={SORT_COLUMN.access}
          label={I18N_KEYS.EXPLORER_COLUMN_ACCESS}
        />
        <MeasureHeads columns={cols()} thresholds={props.thresholds} />
        <Show when={props.git}>
          <GitHeads columns={cols()} />
        </Show>
      </tr>
    </thead>
  );
}

/** The table of the members: the columns of the history are there while `history` is. */
function Rows(props: {
  info: SymbolInfo;
  thresholds: Thresholds | null;
  history: ActivityById | null;
  rows: readonly MemberRow[];
  onPick: (row: MemberRow) => void;
}) {
  const columns = () => columnsFor(props.history !== null);
  return (
    <div class={styles.scroll}>
      <table {...columns().attrs()}>
        <ColumnWidths columns={columns()} />
        <Head thresholds={props.thresholds} git={props.history !== null} />
        <tbody>
          <For each={props.rows}>
            {(row) => (
              <Row
                row={row}
                path={props.info.path}
                activity={props.history}
                onPick={props.onPick}
              />
            )}
          </For>
        </tbody>
      </table>
    </div>
  );
}

/** Tab, filter chips and member table of the selected type (mock 2). Choosing a member is a real
 * button, so the table works with the keyboard. */
export function MemberTable(props: {
  info: SymbolInfo;
  thresholds: Thresholds | null;
  onPick: (row: MemberRow) => void;
}) {
  const history = createMemberHistory(() => props.info);
  const rows = () => tableRows(props.info.members, memberChip(), memberSort(), history());
  return (
    <div class={styles.table}>
      <div class={styles.bar} role="tablist">
        <BareButton role={ARIA_ROLE.tab} aria-selected={true} class={styles.tab}>
          {t(I18N_KEYS.EXPLORER_TAB_MEMBERS, {
            count: metricValue(props.info.members.length, currentLanguage()),
          })}
        </BareButton>
        <Show when={annotationsAvailable() !== false}>
          <ShowTextSwitch />
        </Show>
        <Chips chip={memberChip()} onChip={setMemberChip} />
      </div>
      <Show
        when={props.info.members.length > 0}
        fallback={<p class={styles.empty}>{t(I18N_KEYS.EXPLORER_NO_MEMBERS)}</p>}
      >
        <Rows
          info={props.info}
          thresholds={props.thresholds}
          history={history()}
          rows={rows()}
          onPick={props.onPick}
        />
      </Show>
    </div>
  );
}
