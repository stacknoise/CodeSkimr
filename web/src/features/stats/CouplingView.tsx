// explorer-jump: each file of a pair opens its first type in the explorer through openFile
import { createMemo, For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { SidePanel as Frame, SidePanelHead } from "../../shared/layout/SidePanel";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHeads } from "../../shared/table/SortHeads";
import { sortedBy } from "../../shared/table/sort";
import { LinkButton } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import { Pill } from "../../shared/ui/Pill";
import { ChoiceSelect } from "../../shared/ui/ChoiceSelect";
import { Select } from "../../shared/ui/Select";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import { LanguageSelect } from "../../shared/ui/LanguageSelect";
import { projectLanguages } from "../projects/languages";
import { setStatsLanguage, statsLanguage } from "./stats";
import { count, stamp } from "../projects/format";
import {
  CC_COLUMN,
  CC_COLUMNS,
  CC_MAX_FILES,
  CC_MINS,
  CC_MONTHS,
  CC_PAIR_ARROW,
  CC_PERCENT_UNIT,
  CC_PERCENT_SIGN,
  CC_TABLE_KEY,
  CC_TONE,
  CC_WINDOWS,
  FOCUSABLE,
  HOT_SOURCE,
  HOT_SOURCE_OPTIONS,
  MS_PER_SECOND,
} from "./consts";
import {
  ccGitOn,
  ccHidden,
  ccMin,
  ccMonths,
  ccSkipLarge,
  ccSkipUpdates,
  ccSort,
  ccSource,
  ccWindow,
  currentPair,
  ccSelected,
  openFile,
  pairKey,
  selectCc,
  setCcHidden,
  setCcMin,
  setCcMonths,
  setCcSource,
  setCcSkipLarge,
  setCcSkipUpdates,
  setCcWindow,
  sortCc,
} from "./coupling";
import { panelWidth } from "./layout";
import { onSelectKey } from "./selectKey";
import type { CoupledPair, HotSource, ShownCoupling } from "./types";
import styles from "./CouplingView.module.css";
import { bindSortToAddress } from "../../shared/table/addressSort";

const columns = createTableColumns(
  CC_TABLE_KEY,
  CC_COLUMNS.map((column) => column.id),
);

/** The value of a pair in a column of the table. */
const VALUES: Record<string, (pair: CoupledPair) => string | number> = {
  [CC_COLUMN.a]: (pair) => pair.a,
  [CC_COLUMN.b]: (pair) => pair.b,
  [CC_COLUMN.shared]: (pair) => pair.shared,
  [CC_COLUMN.coupling]: (pair) => pair.coupling,
  [CC_COLUMN.link]: (pair) => String(pair.hidden),
  [CC_COLUMN.last]: (pair) => pair.last,
};

function valueOf(pair: CoupledPair, column: string): string | number {
  return (VALUES[column] ?? ((one: CoupledPair) => one.a))(pair);
}

function moment(seconds: number): string {
  return stamp(seconds * MS_PER_SECOND, currentLanguage());
}

/** A dropdown of whole numbers, each shown with its own text. */
function NumberField(props: {
  label: MessageKey;
  values: readonly number[];
  current: number;
  option: MessageKey;
  onChoose: (value: number) => void;
}) {
  return (
    <label class={styles.field}>
      <span class={styles.label}>{t(props.label)}</span>
      <Select
        value={String(props.current)}
        onChange={(event) => props.onChoose(Number(event.currentTarget.value))}
      >
        {/* dropdown-order: the values are numbers in ascending order */}
        <For each={props.values}>
          {(value) => (
            <option value={String(value)} selected={value === props.current}>
              {t(props.option, { count: value })}
            </option>
          )}
        </For>
      </Select>
    </label>
  );
}

/** The choice of the source, shown only while the project reads its Git history. */
function Source() {
  return (
    <Show when={ccGitOn()}>
      <ChoiceSelect
        label={t(I18N_KEYS.STATS_HOT_SOURCE_LABEL)}
        options={HOT_SOURCE_OPTIONS.map((option) => ({ id: option.id, text: t(option.label) }))}
        value={ccSource()}
        onChange={(id) => setCcSource(id as HotSource)}
      />
    </Show>
  );
}

function Period(props: { git: boolean }) {
  return (
    <Show
      when={props.git}
      fallback={
        <NumberField
          label={I18N_KEYS.STATS_CC_WINDOW_LABEL}
          values={CC_WINDOWS}
          current={ccWindow()}
          option={I18N_KEYS.STATS_HOT_WINDOW_OPTION}
          onChoose={setCcWindow}
        />
      }
    >
      <NumberField
        label={I18N_KEYS.STATS_CC_WINDOW_LABEL}
        values={CC_MONTHS}
        current={ccMonths()}
        option={I18N_KEYS.STATS_HOT_GIT_WINDOW_OPTION}
        onChoose={setCcMonths}
      />
    </Show>
  );
}

/** The switches that only the scan variant knows. */
function ScanSwitches() {
  return (
    <>
      <ToggleSwitch class={styles.field} checked={ccSkipLarge()} onChange={setCcSkipLarge}>
        {t(I18N_KEYS.STATS_CC_SKIP_LARGE, { count: CC_MAX_FILES })}
      </ToggleSwitch>
      <ToggleSwitch class={styles.field} checked={ccSkipUpdates()} onChange={setCcSkipUpdates}>
        {t(I18N_KEYS.STATS_CC_SKIP_UPDATES)}
      </ToggleSwitch>
    </>
  );
}

function Bar(props: { project: number; source: HotSource }) {
  const git = () => props.source === HOT_SOURCE.git;
  return (
    <div class={styles.bar}>
      <Source />
      <Period git={git()} />
      <NumberField
        label={I18N_KEYS.STATS_CC_MIN_LABEL}
        values={CC_MINS}
        current={ccMin()}
        option={git() ? I18N_KEYS.STATS_CC_GIT_MIN_OPTION : I18N_KEYS.STATS_CC_MIN_OPTION}
        onChoose={setCcMin}
      />
      <LanguageSelect
        languages={projectLanguages(props.project)}
        value={statsLanguage()}
        onChange={setStatsLanguage}
      />
      <ToggleSwitch class={styles.field} checked={ccHidden()} onChange={setCcHidden}>
        {t(I18N_KEYS.STATS_CC_ONLY_HIDDEN)}
      </ToggleSwitch>
      <Show when={!git()}>
        <ScanSwitches />
      </Show>
    </div>
  );
}

/** The chip that says whether the code connects the two files of a pair. */
function LinkPill(props: { hidden: boolean }) {
  return (
    <Pill tone={props.hidden ? CC_TONE.hidden : CC_TONE.linked}>
      {t(props.hidden ? I18N_KEYS.STATS_CC_HIDDEN : I18N_KEYS.STATS_CC_LINKED)}
    </Pill>
  );
}

function Card(props: { value: string; label: string; note: string }) {
  return (
    <div class={styles.kpi}>
      <div class={styles.kpiLabel}>{props.label}</div>
      <div class={styles.kpiValue}>{props.value}</div>
      <div class={styles.kpiNote}>{props.note}</div>
    </div>
  );
}

function Cards(props: { answer: ShownCoupling }) {
  const language = currentLanguage;
  const git = () => props.answer.source === HOT_SOURCE.git;
  return (
    <div class={styles.kpis}>
      <Card
        label={t(I18N_KEYS.STATS_CC_KPI_PAIRS)}
        value={count(props.answer.total, language())}
        note={t(git() ? I18N_KEYS.STATS_CC_GIT_KPI_PAIRS_NOTE : I18N_KEYS.STATS_CC_KPI_PAIRS_NOTE, {
          count: ccMin(),
        })}
      />
      <Card
        label={t(I18N_KEYS.STATS_CC_KPI_HIDDEN)}
        value={count(props.answer.hidden, language())}
        note={t(I18N_KEYS.STATS_CC_KPI_HIDDEN_NOTE)}
      />
      <Card
        label={t(git() ? I18N_KEYS.STATS_CC_GIT_KPI_COMMITS : I18N_KEYS.STATS_CC_KPI_SCANS)}
        value={count(props.answer.scans, language())}
        note={t(
          git() ? I18N_KEYS.STATS_CC_GIT_KPI_COMMITS_NOTE : I18N_KEYS.STATS_CC_KPI_SCANS_NOTE,
          {
            skipped: props.answer.skipped,
          },
        )}
      />
      <Card
        label={t(I18N_KEYS.STATS_CC_KPI_GRAIN)}
        value={t(
          git() ? I18N_KEYS.STATS_CC_GIT_KPI_GRAIN_VALUE : I18N_KEYS.STATS_CC_KPI_GRAIN_VALUE,
        )}
        note={t(git() ? I18N_KEYS.STATS_CC_GIT_KPI_GRAIN_NOTE : I18N_KEYS.STATS_CC_KPI_GRAIN_NOTE)}
      />
    </div>
  );
}

function FileCell(props: { path: string; type: number | null }) {
  return (
    <td class={styles.path} title={props.path}>
      <Show when={props.type !== null} fallback={props.path}>
        <LinkButton
          title={t(I18N_KEYS.STATS_HOT_OPEN_EXPLORER)}
          onClick={(event) => {
            event.stopPropagation();
            openFile(props.type);
          }}
        >
          {props.path}
        </LinkButton>
      </Show>
    </td>
  );
}

function Row(props: { pair: CoupledPair }) {
  const chosen = () => pairKey(props.pair) === ccSelected();
  const choose = () => selectCc(pairKey(props.pair));
  return (
    <tr
      class={cx(chosen() && styles.selected)}
      tabindex={FOCUSABLE}
      aria-current={chosen()}
      onClick={choose}
      onKeyDown={(event) => {
        if (event.target === event.currentTarget) {
          onSelectKey(event, choose);
        }
      }}
    >
      <FileCell path={props.pair.a} type={props.pair.type_a} />
      <FileCell path={props.pair.b} type={props.pair.type_b} />
      <td class={styles.num}>{props.pair.shared}</td>
      <td class={styles.num}>
        <span class={styles.bar2}>
          <i
            class={cx(styles.fill, props.pair.hidden && styles.hiddenFill)}
            style={{ width: `${props.pair.coupling}${CC_PERCENT_UNIT}` }}
          />
        </span>
        {props.pair.coupling}
        {CC_PERCENT_SIGN}
      </td>
      <td>
        <LinkPill hidden={props.pair.hidden} />
      </td>
      <td class={styles.num}>{moment(props.pair.last)}</td>
    </tr>
  );
}

function Table(props: { answer: ShownCoupling }) {
  bindSortToAddress(CC_TABLE_KEY, ccSort, sortCc);
  const heads = () =>
    props.answer.source === HOT_SOURCE.git
      ? CC_COLUMNS.map((column) =>
          column.id === CC_COLUMN.shared
            ? { ...column, label: I18N_KEYS.STATS_CC_GIT_COL_SHARED }
            : column,
        )
      : CC_COLUMNS;
  const shown = () => sortedBy(props.answer.pairs, ccSort(), valueOf, currentLanguage());
  return (
    <table class={styles.table} {...columns.attrs()} aria-label={t(I18N_KEYS.STATS_CC_TABLE_LABEL)}>
      <ColumnWidths columns={columns} />
      <thead>
        <SortHeads columns={columns} heads={heads()} sort={ccSort()} onSort={sortCc} />
      </thead>
      <tbody>
        <For each={shown()}>{(pair) => <Row pair={pair} />}</For>
      </tbody>
    </table>
  );
}

function Recent(props: { pair: CoupledPair; git: boolean }) {
  return (
    <>
      <div class={styles.label}>
        {t(props.git ? I18N_KEYS.STATS_CC_GIT_DETAIL_RECENT : I18N_KEYS.STATS_CC_DETAIL_RECENT)}
      </div>
      <For each={props.pair.recent}>
        {(scan) => (
          <div class={styles.recent}>
            <span class={styles.when}>{moment(scan.created)}</span>
            <span>{t(I18N_KEYS.STATS_CC_DETAIL_RECENT_LINE, { files: scan.changed })}</span>
          </div>
        )}
      </For>
    </>
  );
}

function Details(props: { pair: CoupledPair; source: HotSource }) {
  const git = () => props.source === HOT_SOURCE.git;
  return (
    <>
      <SidePanelHead title={`${props.pair.a}${CC_PAIR_ARROW}${props.pair.b}`} code />
      <div>
        <LinkPill hidden={props.pair.hidden} />
      </div>
      <p class={styles.fact}>
        {t(git() ? I18N_KEYS.STATS_CC_GIT_DETAIL_SHARED : I18N_KEYS.STATS_CC_DETAIL_SHARED, {
          shared: props.pair.shared,
          changes: Math.min(props.pair.changes_a, props.pair.changes_b),
        })}
      </p>
      <p class={styles.fact}>
        <span class={styles.label}>{t(I18N_KEYS.STATS_CC_DETAIL_CODE)}: </span>
        {t(
          props.pair.hidden
            ? I18N_KEYS.STATS_CC_DETAIL_CODE_HIDDEN
            : I18N_KEYS.STATS_CC_DETAIL_CODE_LINKED,
        )}
      </p>
      <Recent pair={props.pair} git={git()} />
      <div class={styles.buttons}>
        <Open type={props.pair.type_a} label={I18N_KEYS.STATS_CC_OPEN_A} />
        <Open type={props.pair.type_b} label={I18N_KEYS.STATS_CC_OPEN_B} />
      </div>
      <p class={styles.note}>{t(git() ? I18N_KEYS.STATS_CC_GIT_NOTE : I18N_KEYS.STATS_CC_NOTE)}</p>
    </>
  );
}

function Open(props: { type: number | null; label: MessageKey }) {
  return (
    <LinkButton
      disabled={props.type === null}
      title={props.type === null ? t(I18N_KEYS.STATS_CC_NO_TYPE) : undefined}
      onClick={() => openFile(props.type)}
    >
      {t(props.label)}
    </LinkButton>
  );
}

function Panel(props: { source: HotSource }) {
  return (
    <Frame pane={panelWidth} label={t(I18N_KEYS.STATS_CC_DETAIL_TITLE)} sticky>
      <Show
        when={currentPair()}
        fallback={<p class={styles.note}>{t(I18N_KEYS.STATS_CC_DETAIL_SELECT)}</p>}
      >
        {(pair) => <Details pair={pair()} source={props.source} />}
      </Show>
    </Frame>
  );
}

/** The change coupling of a project (ADR 0220, mock 89): pairs of files that changed in the same
 * scans, with the share of the scans they have in common and whether the code connects them. */
export function CouplingView(props: { project: number; answer: ShownCoupling }) {
  const git = () => props.answer.source === HOT_SOURCE.git;
  const many = createMemo(() => props.answer.pairs.length > 0);
  return (
    <>
      <p class={styles.subtitle}>
        {t(git() ? I18N_KEYS.STATS_CC_GIT_SUBTITLE : I18N_KEYS.STATS_CC_SUBTITLE)}
      </p>
      <Bar project={props.project} source={props.answer.source} />
      <Cards answer={props.answer} />
      <Show
        when={many()}
        fallback={
          <p class={styles.empty}>
            {props.answer.scans === 0
              ? t(git() ? I18N_KEYS.STATS_CC_GIT_TOO_FEW : I18N_KEYS.STATS_CC_TOO_FEW, {
                  scans: props.answer.scans,
                })
              : t(I18N_KEYS.STATS_CC_EMPTY)}
          </p>
        }
      >
        <div class={styles.split}>
          <div class={styles.card}>
            <Table answer={props.answer} />
            <p class={styles.shown}>
              {t(I18N_KEYS.STATS_CC_SHOWN, {
                shown: props.answer.pairs.length,
                total: props.answer.total,
              })}
            </p>
          </div>
          <Panel source={props.answer.source} />
        </div>
      </Show>
    </>
  );
}
