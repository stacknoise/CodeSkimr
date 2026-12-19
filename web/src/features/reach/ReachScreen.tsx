import { createSignal, For, type JSX, type Resource, Show } from "solid-js";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { activeProject } from "../../shared/project/active";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHead } from "../../shared/table/SortHead";
import type { SortState } from "../../shared/table/sort";
import { cx } from "../../shared/ui/cx";
import { SidePanel, SidePanelHead } from "../../shared/layout/SidePanel";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { Pill } from "../../shared/ui/Pill";
import { LanguageSelect } from "../../shared/ui/LanguageSelect";
import { Select } from "../../shared/ui/Select";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import { TONE } from "../../shared/ui/consts";
import { ExplorerLink } from "../explorer/ExplorerLink";
import { ListFailure } from "../explorer/ListFailure";
import { splitName } from "../change/names";
import { count } from "../projects/format";
import { projects } from "../projects/projects";
import type { ProjectRow } from "../projects/types";
import {
  INDIRECT_FROM_STEPS,
  PERCENT,
  REACH_COLUMNS,
  SPACE,
  REACH_FILTER,
  REACH_FILTERS,
  REACH_STATE,
  REACH_TABLE_KEY,
  STATE_PILL,
  TEST_KIND,
  VISIBILITIES,
  VISIBILITY_ALL,
} from "./consts";
import { panelWidth } from "./layout";
import { createReachingTests, createReachList } from "./reachList";
import type { ReachingTest, ReachRow, ReachTotals, UntestedAnswer } from "./types";
import styles from "./ReachScreen.module.css";
import { createAddressSort } from "../../shared/table/addressSort";

const columns = createTableColumns(
  REACH_TABLE_KEY,
  REACH_COLUMNS.map((column) => column.id),
  false,
);

/** The place a row of the list is as the explorer takes it. */
function placeOf(row: ReachRow) {
  return {
    id: row.id,
    qualified_name: row.qualified_name,
    kind: row.kind,
    layer: null,
    line: null,
  };
}

/** The share of the callables of production code that a test reaches, in whole percent. */
function reachedPercent(totals: ReachTotals): number {
  const reached = totals.direct + totals.indirect;
  return totals.symbols === 0 ? 0 : Math.round((reached / totals.symbols) * PERCENT);
}

function Card(props: { title: string; value: string; detail: string }) {
  return (
    <div class={styles.stat}>
      <span class={styles.statTitle}>{props.title}</span>
      <span class={styles.statValue}>{props.value}</span>
      <span class={styles.note}>{props.detail}</span>
    </div>
  );
}

/** The four numbers on top: how much of the code the tests reach, what they do not, what only over
 * many steps, and how many tests there are. */
function Cards(props: { totals: ReachTotals }) {
  const language = currentLanguage;
  return (
    <div class={styles.stats}>
      <Card
        title={t(I18N_KEYS.REACH_CARD_REACHED)}
        value={t(I18N_KEYS.REACH_CARD_REACHED_VALUE, { percent: reachedPercent(props.totals) })}
        detail={t(I18N_KEYS.REACH_CARD_REACHED_DETAIL, {
          reached: count(props.totals.direct + props.totals.indirect, language()),
          total: count(props.totals.symbols, language()),
        })}
      />
      <Card
        title={t(I18N_KEYS.REACH_CARD_NOT_REACHED)}
        value={count(props.totals.not_reached, language())}
        detail={t(I18N_KEYS.REACH_CARD_NOT_REACHED_DETAIL, {
          public: count(props.totals.not_reached_public, language()),
        })}
      />
      <Card
        title={t(I18N_KEYS.REACH_CARD_INDIRECT)}
        value={count(props.totals.indirect, language())}
        detail={t(I18N_KEYS.REACH_CARD_INDIRECT_DETAIL, { steps: INDIRECT_FROM_STEPS })}
      />
      <Card
        title={t(I18N_KEYS.REACH_CARD_TESTS)}
        value={count(props.totals.tests, language())}
        detail={t(I18N_KEYS.REACH_CARD_TESTS_DETAIL)}
      />
    </div>
  );
}

function StatePill(props: { row: ReachRow }) {
  const pill = () => STATE_PILL[props.row.reach];
  const hint = () =>
    props.row.reach === REACH_STATE.notReached
      ? t(I18N_KEYS.REACH_STATE_NOT_REACHED_HINT)
      : t(
          props.row.reach === REACH_STATE.direct
            ? I18N_KEYS.REACH_STATE_DIRECT_HINT
            : I18N_KEYS.REACH_STATE_INDIRECT_HINT,
          { count: props.row.distance ?? 0 },
        );
  return (
    <Pill tone={pill().tone} title={hint()}>
      {t(pill().label)}
    </Pill>
  );
}

/** The chip of a way that is made of certain references only, or of at least one probable one. */
function CheckChip(props: { checked: boolean }) {
  return (
    <Pill
      compact
      tone={props.checked ? TONE.good : TONE.neutral}
      title={t(
        props.checked ? I18N_KEYS.REACH_CHIP_CHECKED_HINT : I18N_KEYS.REACH_CHIP_ASSUMED_HINT,
      )}
    >
      {t(props.checked ? I18N_KEYS.REACH_CHIP_CHECKED : I18N_KEYS.REACH_CHIP_ASSUMED)}
    </Pill>
  );
}

function Row(props: { row: ReachRow; selected: boolean; onPick: () => void }) {
  return (
    <tr class={cx(props.selected && styles.selected)} onClick={props.onPick}>
      <td>
        <ExplorerLink class={styles.jump} place={placeOf(props.row)}>
          {splitName(props.row.qualified_name).short}
        </ExplorerLink>
      </td>
      <td class={styles.path}>{splitName(props.row.qualified_name).owner}</td>
      <td class={styles.path} title={props.row.path}>
        {props.row.path}
      </td>
      <td>{props.row.visibility ?? ""}</td>
      <td class={styles.number}>{count(props.row.usages, currentLanguage())}</td>
      <td class={styles.state}>
        <StatePill row={props.row} />
        {SPACE}
        <Show when={props.row.reach !== REACH_STATE.notReached}>
          <CheckChip checked={props.row.checked} />
        </Show>
      </td>
    </tr>
  );
}

function TableHead(props: { sort: SortState | null; onSort: (sort: SortState | null) => void }) {
  return (
    <thead>
      <tr>
        <For each={REACH_COLUMNS}>
          {(column) => (
            <SortHead
              columns={columns}
              id={column.id}
              label={t(column.label)}
              sort={props.sort}
              numeric={column.number}
              numberClass={styles.number}
              onSort={props.onSort}
            />
          )}
        </For>
      </tr>
    </thead>
  );
}

function Table(props: {
  rows: readonly ReachRow[];
  selected: number | null;
  sort: SortState | null;
  onSort: (sort: SortState | null) => void;
  onPick: (id: number) => void;
}) {
  return (
    <div class={styles.wrap}>
      <table class={styles.table} {...columns.attrs()}>
        <ColumnWidths columns={columns} />
        <TableHead sort={props.sort} onSort={props.onSort} />
        <tbody>
          <For each={props.rows}>
            {(row) => (
              <Row
                row={row}
                selected={props.selected === row.id}
                onPick={() => props.onPick(row.id)}
              />
            )}
          </For>
        </tbody>
      </table>
    </div>
  );
}

/** The tests that reach the selected symbol, the nearest first, each with its steps and the first
 * call of its way. */
function Panel(props: { project: number; row: ReachRow | undefined; onlyChecked: boolean }) {
  const tests = createReachingTests(
    () => props.project,
    () => props.row?.id ?? null,
    () => props.onlyChecked,
  );
  return (
    <SidePanel pane={panelWidth} label={t(I18N_KEYS.REACH_PANEL_LABEL)} sticky>
      <Show when={props.row} fallback={<p class={styles.note}>{t(I18N_KEYS.REACH_PANEL_PICK)}</p>}>
        {(row) => (
          <>
            <SidePanelHead
              kind={row().kind}
              title={splitName(row().qualified_name).short}
              label={row().qualified_name}
              code
            />
            <div class={cx(styles.note, styles.pathLine)}>{row().path}</div>
            <div class={styles.note}>
              {t(I18N_KEYS.REACH_PANEL_USAGES)}:{SPACE}
              {t(I18N_KEYS.REACH_PANEL_USAGES_VALUE, { count: row().usages })}
            </div>
            <div class={styles.title}>{t(I18N_KEYS.REACH_PANEL_TESTS)}</div>
            <Show when={tests.error}>
              <p class={styles.note}>{t(I18N_KEYS.REACH_PANEL_FAILED)}</p>
            </Show>
            <Show when={tests.latest}>
              {(answer) => <TestList total={answer().total} tests={answer().tests} />}
            </Show>
          </>
        )}
      </Show>
    </SidePanel>
  );
}

function TestItem(props: { test: ReachingTest }) {
  const place = () => ({
    id: props.test.id,
    qualified_name: props.test.qualified_name,
    kind: TEST_KIND,
    layer: null,
    line: null,
  });
  return (
    <li>
      <ExplorerLink class={styles.jump} place={place()}>
        {splitName(props.test.qualified_name).short}
      </ExplorerLink>
      {SPACE}
      <CheckChip checked={props.test.checked} />
      <div class={styles.note}>
        {t(I18N_KEYS.REACH_PANEL_STEPS, { count: props.test.distance })}
        <Show when={props.test.first_step}>
          {(step) => ` · ${t(I18N_KEYS.REACH_PANEL_FIRST, { name: splitName(step()).short })}`}
        </Show>
      </div>
    </li>
  );
}

function TestList(props: { total: number; tests: readonly ReachingTest[] }): JSX.Element {
  return (
    <>
      <Show when={props.tests.length === 0}>
        <p class={styles.note}>{t(I18N_KEYS.REACH_PANEL_NONE)}</p>
      </Show>
      <ul class={styles.tests}>
        <For each={props.tests}>{(test) => <TestItem test={test} />}</For>
      </ul>
      <Show when={props.total > props.tests.length}>
        <p class={styles.note}>{t(I18N_KEYS.REACH_PANEL_MORE, { total: props.total })}</p>
      </Show>
    </>
  );
}

function ChoiceField(props: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  children: JSX.Element;
}) {
  return (
    <label class={styles.field}>
      {props.label}
      <Select value={props.value} onChange={(event) => props.onChange(event.currentTarget.value)}>
        {props.children}
      </Select>
    </label>
  );
}

/** The state of the filters of the list. */
function createFilterState() {
  const [filter, setFilter] = createSignal<string>(REACH_FILTER.needsTest);
  const [visibility, setVisibility] = createSignal(VISIBILITY_ALL);
  const [language, setLanguage] = createSignal<string | null>(null);
  const [onlyChecked, setOnlyChecked] = createSignal(false);
  return {
    filter,
    setFilter,
    visibility,
    setVisibility,
    language,
    setLanguage,
    onlyChecked,
    setOnlyChecked,
  };
}

type FilterState = ReturnType<typeof createFilterState>;

/** The dropdown of the visibility; "all" first, the others by their texts. */
function VisibilityField(props: { value: string; onChange: (value: string) => void }) {
  const visibilities = () => sortedOptions(VISIBILITIES, (item) => t(item.label));
  return (
    <ChoiceField
      label={t(I18N_KEYS.REACH_VISIBILITY_LABEL)}
      value={props.value}
      onChange={props.onChange}
    >
      <option value={VISIBILITY_ALL}>{t(I18N_KEYS.REACH_VISIBILITY_ALL)}</option>
      <For each={visibilities()}>{(item) => <option value={item.id}>{t(item.label)}</option>}</For>
    </ChoiceField>
  );
}

/** The dropdowns and the switch that narrow the list. */
function Filters(props: { state: FilterState; languages: readonly string[] }) {
  const state = props.state;
  const filters = () => sortedOptions(REACH_FILTERS, (item) => t(item.label));
  return (
    <div class={styles.filters}>
      <ChoiceField
        label={t(I18N_KEYS.REACH_FILTER_LABEL)}
        value={state.filter()}
        onChange={state.setFilter}
      >
        <For each={filters()}>{(item) => <option value={item.id}>{t(item.label)}</option>}</For>
      </ChoiceField>
      <VisibilityField value={state.visibility()} onChange={state.setVisibility} />
      <LanguageSelect
        languages={props.languages}
        value={state.language()}
        onChange={state.setLanguage}
      />
      <ToggleSwitch
        checked={state.onlyChecked()}
        title={t(I18N_KEYS.REACH_ONLY_CHECKED_HINT)}
        onChange={state.setOnlyChecked}
      >
        {t(I18N_KEYS.REACH_ONLY_CHECKED)}
      </ToggleSwitch>
    </div>
  );
}

/** The table with the panel beside it, and the note when the answer was cut. */
function Results(props: {
  project: number;
  answer: UntestedAnswer;
  onlyChecked: boolean;
  sort: SortState | null;
  onSort: (sort: SortState | null) => void;
}) {
  const [selected, setSelected] = createSignal<number | null>(null);
  const picked = () => props.answer.rows.find((row) => row.id === selected());
  return (
    <Show when={props.answer.rows.length > 0}>
      <div class={styles.split}>
        <section class={styles.card}>
          <Table
            rows={props.answer.rows}
            selected={selected()}
            sort={props.sort}
            onSort={props.onSort}
            onPick={setSelected}
          />
          <Show when={props.answer.matching > props.answer.rows.length}>
            <p class={styles.note}>
              {t(I18N_KEYS.REACH_CUT, {
                shown: count(props.answer.rows.length, currentLanguage()),
                total: count(props.answer.matching, currentLanguage()),
              })}
            </p>
          </Show>
        </section>
        <Panel project={props.project} row={picked()} onlyChecked={props.onlyChecked} />
      </div>
    </Show>
  );
}

/** What the answer says apart from its rows: a failure, a project that was not counted, or that
 * nothing is left to list. */
function Notices(props: { answer: Resource<UntestedAnswer> }) {
  const rows = () => (props.answer.error ? 0 : (props.answer.latest?.rows.length ?? 0));
  return (
    <>
      <Show when={props.answer.error}>
        {(error) => <ListFailure error={error()} general={I18N_KEYS.REACH_FAILED} />}
      </Show>
      <Show when={props.answer.latest?.not_counted}>
        <NoticeBox alert text={t(I18N_KEYS.REACH_NOT_COUNTED)} />
      </Show>
      <Show when={props.answer.latest?.count_failed}>
        <NoticeBox alert text={t(I18N_KEYS.REACH_COUNT_FAILED)} />
      </Show>
      <Show when={!props.answer.loading && !props.answer.error && rows() === 0}>
        <p class={styles.note}>{t(I18N_KEYS.REACH_NONE)}</p>
      </Show>
    </>
  );
}

function List(props: { row: ProjectRow }) {
  const state = createFilterState();
  const { filter, visibility, language, onlyChecked } = state;
  const [sort, setSort] = createAddressSort(REACH_TABLE_KEY);
  const answer = createReachList(
    () => props.row,
    () => ({
      filter: filter(),
      visibility: visibility(),
      language: language(),
      onlyChecked: onlyChecked(),
      sort: sort(),
    }),
  );
  return (
    <>
      <Show when={answer.latest}>{(latest) => <Cards totals={latest().totals} />}</Show>
      <Filters state={state} languages={props.row.languages.map((info) => info.language)} />
      <Notices answer={answer} />
      <Show when={answer.error ? undefined : answer.latest}>
        {(latest) => (
          <Results
            project={props.row.id}
            answer={latest()}
            onlyChecked={onlyChecked()}
            sort={sort()}
            onSort={setSort}
          />
        )}
      </Show>
    </>
  );
}

/** The screen "Tests and code" (ADR 0218): the code that no test reaches, or only over many steps,
 * and for a picked symbol the tests that reach it. It shows reachability in the call graph, never
 * line coverage. */
export function ReachScreen() {
  const row = () => projects().find((candidate) => candidate.id === activeProject());
  return (
    <>
      <header>
        <h1>{t(I18N_KEYS.REACH_TITLE)}</h1>
        <p class={styles.sub}>{t(I18N_KEYS.REACH_SUBTITLE)}</p>
      </header>
      <Show when={row()} fallback={<p class={styles.note}>{t(I18N_KEYS.REACH_NO_PROJECT)}</p>}>
        {(shown) => (
          <>
            <List row={shown()} />
            <p class={styles.note}>{t(I18N_KEYS.REACH_NOTE)}</p>
          </>
        )}
      </Show>
    </>
  );
}
