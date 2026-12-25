import {
  createEffect,
  createMemo,
  For,
  Match,
  on,
  onCleanup,
  onMount,
  Show,
  Switch,
} from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { isTyping, useKeydown } from "../../shared/keys/keydown";
import { moveAlongTabs } from "../../shared/keys/tabs";
import { activeProject } from "../../shared/project/active";
import { cx } from "../../shared/ui/cx";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { LanguageSelect } from "../../shared/ui/LanguageSelect";
import { SlowLoad } from "../../shared/ui/SlowLoad";
import { count } from "../projects/format";
import { SOURCE_KIND } from "../projects/consts";
import { projectBusy } from "../projects/busy";
import { projects, refreshProjects } from "../projects/projects";
import { BareButton } from "../../shared/ui/Button";
import { Histogram, Hotspots } from "./Charts";
import { CodeMapView } from "./CodeMapView";
import { codeMap } from "./codeMap";
import { HotspotsView } from "./HotspotsView";
import {
  ccHidden,
  ccMin,
  ccMonths,
  ccSkipLarge,
  ccSkipUpdates,
  ccSource,
  ccWindow,
  coupling,
} from "./coupling";
import { CouplingView } from "./CouplingView";
import { KnowledgeView } from "./KnowledgeView";
import { knowledge } from "./knowledge";
import { hotMonths, hotSource, hotspots, hotWindow } from "./hotspots";
import {
  COUNTER_TONE,
  KEY,
  PANEL_ID,
  ROLE,
  STEP,
  TAB,
  TAB_ID_PREFIX,
  TAB_STOP,
  TABS,
} from "./consts";
import { Filters } from "./Filters";
import { OverviewView, Tile } from "./OverviewView";
import { RankingTable } from "./RankingTable";
import { SidePanel } from "./SidePanel";
import {
  currentRow,
  applyStatsAddress,
  enterProject,
  loadStats,
  moveSelection,
  openRow,
  openRowUsages,
  selectedRow,
  selectRow,
  setStatsLanguage,
  setStatsTests,
  showTab,
  statsAssessment,
  statsFailed,
  statsKinds,
  statsLanguage,
  statsOrder,
  statsAddress,
  statsOverview,
  statsRanking,
  statsSort,
  statsTab,
  statsHideLeftOut,
  statsTests,
  statsMarks,
} from "./stats";
import { keepFailure } from "./keep";
import { LeftOutRows } from "./LeftOut";
import type { Overview, RankingAnswer, RankingName, Row, Tab, UnusedCounts } from "./types";
import { HatchPattern } from "./UsageBar";
import { readStatsAddress, writeStatsAddress } from "./address";
import styles from "./StatsScreen.module.css";

const TAB_IDS = TABS.map((tab) => tab.id);

function unusedTotal(counts: UnusedCounts | undefined): number | null {
  return counts === undefined ? null : counts.likely + counts.public + counts.approximate;
}

function Tabs() {
  const unused = () => unusedTotal(statsOverview()?.unused);
  return (
    <div
      class={styles.tabs}
      role={ROLE.tablist}
      aria-label={t(I18N_KEYS.STATS_TABS_LABEL)}
      onKeyDown={(event) => moveAlongTabs(event, TAB_IDS, statsTab(), showTab, TAB_ID_PREFIX)}
    >
      <For each={TABS}>
        {(tab) => (
          <BareButton
            id={`${TAB_ID_PREFIX}${tab.id}`}
            role={ROLE.tab}
            class={cx(styles.tab, statsTab() === tab.id && styles.on)}
            aria-selected={statsTab() === tab.id}
            aria-controls={PANEL_ID}
            tabIndex={statsTab() === tab.id ? TAB_STOP.on : TAB_STOP.off}
            onClick={() => showTab(tab.id)}
          >
            {t(tab.label)}
            <Show when={tab.id === TAB.unused && unused() !== null}>
              <span class={styles.counter}>{count(unused() ?? 0, currentLanguage())}</span>
            </Show>
          </BareButton>
        )}
      </For>
    </div>
  );
}

function Counter(props: { title: MessageKey; detail: MessageKey; value: number; tone: string }) {
  return (
    <Tile
      title={props.title}
      value={props.value}
      detail={t(props.detail)}
      tone={styles[props.tone as keyof typeof styles]}
    />
  );
}

/** What "no usage found" means, and how the rows split up by assessment. */
function UnusedIntro(props: { counts: UnusedCounts }) {
  return (
    <>
      <p class={styles.notice} role={ROLE.status}>
        <strong>{t(I18N_KEYS.STATS_UNUSED_NOTE_TITLE)}</strong> {t(I18N_KEYS.STATS_UNUSED_NOTE)}
      </p>
      <div class={styles.counters}>
        <Counter
          title={I18N_KEYS.STATS_UNUSED_LIKELY}
          detail={I18N_KEYS.STATS_UNUSED_LIKELY_DETAIL}
          value={props.counts.likely}
          tone={COUNTER_TONE.good}
        />
        <Counter
          title={I18N_KEYS.STATS_UNUSED_PUBLIC}
          detail={I18N_KEYS.STATS_UNUSED_PUBLIC_DETAIL}
          value={props.counts.public}
          tone={COUNTER_TONE.warn}
        />
        <Counter
          title={I18N_KEYS.STATS_UNUSED_APPROXIMATE}
          detail={I18N_KEYS.STATS_UNUSED_APPROXIMATE_DETAIL}
          value={props.counts.approximate}
          tone={COUNTER_TONE.bad}
        />
        <Counter
          title={I18N_KEYS.STATS_UNUSED_TESTS}
          detail={I18N_KEYS.STATS_UNUSED_TESTS_DETAIL}
          value={props.counts.tests_hidden}
          tone={COUNTER_TONE.plain}
        />
      </div>
    </>
  );
}

/** The pictures of the complexity tab: the histogram of all functions and the hotspots among the
 * rows of the ranking. */
function ComplexityCharts(props: { rows: Row[] }) {
  return (
    <Show when={statsOverview()}>
      {(data) => (
        <div class={styles.charts}>
          <Histogram bars={data().complexity.histogram} limit={data().complexity.limit} />
          <Hotspots
            rows={props.rows}
            limit={data().complexity.limit}
            selected={selectedRow()}
            onSelect={(row) => selectRow(row.id)}
          />
        </div>
      )}
    </Show>
  );
}

/** What went wrong when a symbol was kept or an exception lifted. */
function KeepFailure() {
  return (
    <Show when={keepFailure()}>
      {(code) => <p role="alert">{t(I18N_KEYS.STATS_KEEP_FAILED, { code: code() })}</p>}
    </Show>
  );
}

/** The notes below the table of the unused symbols about the ones the exception list leaves out. */
function LeftOutNotes(props: { shown: number; total: number }) {
  return (
    <Show when={props.total > 0}>
      <p class={styles.shown}>{t(I18N_KEYS.STATS_LEFT_OUT_NOTE, { count: props.total })}</p>
      <Show when={props.shown > 0 && props.total > props.shown}>
        <p class={styles.shown}>
          {t(I18N_KEYS.STATS_ROWS_SHOWN, { shown: props.shown, total: props.total })}
        </p>
      </Show>
    </Show>
  );
}

/** What is written below the table: how many rows are shown, the note on a partial sort and the
 * notes on the left-out symbols. */
function TableFooter(props: { answer: RankingAnswer; leftOutShown: number }) {
  const leftOutTotal = () => props.answer.unused?.left_out ?? props.answer.left_out.length;
  return (
    <>
      <p class={styles.shown}>
        {t(I18N_KEYS.STATS_ROWS_SHOWN, {
          shown: props.answer.rows.length,
          total: props.answer.total,
        })}
      </p>
      <LeftOutNotes shown={props.leftOutShown} total={leftOutTotal()} />
    </>
  );
}

/** What the table says when it has no row: nothing found, and how many symbols the exception list
 * leaves out of that. */
function EmptyTable(props: { answer: RankingAnswer }) {
  return (
    <>
      <p class={styles.empty}>{t(I18N_KEYS.STATS_EMPTY)}</p>
      <LeftOutNotes
        shown={0}
        total={props.answer.unused?.left_out ?? props.answer.left_out.length}
      />
    </>
  );
}

function TableCard(props: {
  ranking: RankingName;
  answer: RankingAnswer;
  project: number;
  editable: boolean;
}) {
  /** The symbols the exception list leaves out stand on top, unless the switch hides them. */
  const leftOut = () =>
    props.ranking === TAB.unused && !statsHideLeftOut() ? props.answer.left_out : [];
  return (
    <div class={styles.tableCard}>
      <Show
        when={props.answer.rows.length > 0 || leftOut().length > 0}
        fallback={<EmptyTable answer={props.answer} />}
      >
        <RankingTable
          ranking={props.ranking}
          rows={props.answer.rows}
          selected={selectedRow()}
          keep={{ project: props.project, editable: props.editable }}
          leading={
            <LeftOutRows
              items={leftOut()}
              target={{
                project: props.project,
                editable: props.editable,
                selected: selectedRow(),
                onSelect: selectRow,
                onOpen: (item) => openRow(props.project, item.row),
              }}
            />
          }
          onSelect={(row) => selectRow(row.id)}
          onOpen={(row) => openRow(props.project, row)}
        />
        <TableFooter answer={props.answer} leftOutShown={leftOut().length} />
      </Show>
    </div>
  );
}

/** The languages of a project and whether it has a project file to write (every project has). */
function useProjectInfo(project: () => number) {
  const row = () => projects().find((entry) => entry.id === project());
  return {
    languages: () => (row()?.languages ?? []).map((info) => info.language),
    editable: () => row() !== undefined,
  };
}

function RankingView(props: { ranking: RankingName; answer: RankingAnswer; project: number }) {
  const { languages, editable } = useProjectInfo(() => props.project);
  return (
    <>
      <Show when={props.ranking === TAB.unused && props.answer.unused}>
        {(counts) => <UnusedIntro counts={counts()} />}
      </Show>
      <Show when={props.ranking === TAB.complexity}>
        <ComplexityCharts rows={props.answer.rows} />
      </Show>
      <Filters ranking={props.ranking} languages={languages()} />
      <Show when={props.ranking === TAB.unused}>
        <KeepFailure />
      </Show>
      <div class={styles.split}>
        <TableCard
          ranking={props.ranking}
          answer={props.answer}
          project={props.project}
          editable={editable()}
        />
        <SidePanel
          row={currentRow()}
          onOpen={(row) => openRow(props.project, row)}
          onUsages={openRowUsages}
        />
      </div>
    </>
  );
}

/** The keys of a ranking: arrows move the selection, Enter opens the explorer, U the usages. */
function useRankingKeys(project: () => number | null) {
  useKeydown((event) => {
    const [row, id] = [currentRow(), project()];
    const modified = event.ctrlKey || event.altKey || event.metaKey;
    if (event.defaultPrevented || modified || isTyping(event.target)) {
      return;
    }
    if (OWN_TABS.includes(statsTab())) {
      return;
    }
    if (event.key === KEY.up || event.key === KEY.down) {
      moveSelection(event.key === KEY.up ? STEP.up : STEP.down);
      event.preventDefault();
    } else if (
      row !== null &&
      id !== null &&
      event.key === KEY.open &&
      !(event.target instanceof HTMLButtonElement)
    ) {
      openRow(id, row);
    } else if (row !== null && event.key.toLowerCase() === KEY.usages) {
      openRowUsages(row);
    }
  });
}

/** Loads the view again whenever the project, its newest scan, the tab or a filter changes. */
function useLoading(project: () => number | null) {
  const wanted = () => [
    project(),
    statsTab(),
    statsTests(),
    statsKinds(),
    statsLanguage(),
    statsOrder(),
    statsAssessment(),
    statsSort(),
    hotWindow(),
    hotMonths(),
    hotSource(),
    ccWindow(),
    ccMonths(),
    ccSource(),
    ccMin(),
    ccHidden(),
    ccSkipLarge(),
    ccSkipUpdates(),
  ];
  createEffect(
    on(wanted, () => {
      const id = project();
      if (id !== null) {
        enterProject(id);
        void loadStats(id);
      }
    }),
  );
  reloadAfterScan(project);
}

/** Loads again when a scan ends: the open project stays and its newest scan is another one. A scan
 * that changed nothing leaves the snapshot as it is, so the end of the scan itself loads, too; if
 * both happen, the newer load replaces the older one (`latest`). */
function reloadAfterScan(project: () => number | null) {
  const newest = () => {
    const row = projects().find((entry) => entry.id === project());
    return row === undefined ? undefined : (row.scan?.snapshot ?? null);
  };
  createEffect(
    on(
      () => [project(), projectBusy(project())] as const,
      ([id, busy], before) => {
        if (id !== null && busy === false && before?.[0] === id && before[1]) {
          void loadStats(id, true);
        }
      },
    ),
  );
  createEffect(
    on(
      () => [project(), newest()] as const,
      ([id, now], before) => {
        const [was, scan] = before ?? [];
        if (id !== null && id === was && scan !== undefined && now !== undefined && now !== scan) {
          void loadStats(id, true);
        }
      },
      { defer: true },
    ),
  );
}

function Head(props: { name: string | undefined }) {
  return (
    <div class={styles.head}>
      <h1>{t(I18N_KEYS.STATS_TITLE)}</h1>
      <span class={styles.meta}>{props.name}</span>
      <BareButton
        class={cx(styles.toggle, statsTests() && styles.toggleOn)}
        aria-pressed={statsTests()}
        onClick={() => setStatsTests(!statsTests())}
      >
        {t(I18N_KEYS.STATS_TESTS_TOGGLE)}
      </BareButton>
    </div>
  );
}

/** The ranking tabs: the table of the symbols, once a scan exists. */
function RankingBody(props: { project: number; tab: RankingName; answer: RankingAnswer }) {
  return (
    <Show
      when={props.answer.snapshot !== null}
      fallback={<p class={styles.empty}>{t(I18N_KEYS.STATS_NO_SCAN)}</p>}
    >
      <RankingView ranking={props.tab} answer={props.answer} project={props.project} />
    </Show>
  );
}

/** The overview: the cards, once a scan exists. */
function OverviewBody(props: { project: number; data: Overview }) {
  const { languages } = useProjectInfo(() => props.project);
  return (
    <Show
      when={props.data.snapshot !== null}
      fallback={<p class={styles.empty}>{t(I18N_KEYS.STATS_NO_SCAN)}</p>}
    >
      <>
        <div class={styles.overviewFilter}>
          <LanguageSelect
            languages={languages()}
            value={statsLanguage()}
            onChange={setStatsLanguage}
          />
        </div>
        <OverviewView
          data={props.data}
          onShowAll={showTab}
          onOpen={(row) => openRow(props.project, row)}
        />
      </>
    </Show>
  );
}

/** The tabs that have a view of their own, not a ranking. */
const OWN_TABS: readonly Tab[] = [
  TAB.overview,
  TAB.hotspots,
  TAB.codeMap,
  TAB.changeCoupling,
  TAB.knowledge,
];

function Body(props: { project: number; tab: Tab }) {
  return (
    <Switch>
      <Match when={props.tab === TAB.overview && statsOverview()}>
        {(data) => <OverviewBody project={props.project} data={data()} />}
      </Match>
      <Match when={props.tab === TAB.codeMap && codeMap()}>
        {(answer) => <CodeMapView answer={answer()} />}
      </Match>
      <Match when={props.tab === TAB.hotspots && hotspots()}>
        {(answer) => <HotspotsView project={props.project} answer={answer()} />}
      </Match>
      <Match when={props.tab === TAB.changeCoupling && coupling()}>
        {(answer) => <CouplingView project={props.project} answer={answer()} />}
      </Match>
      <Match when={props.tab === TAB.knowledge && knowledge()}>
        {(answer) => <KnowledgeView project={props.project} answer={answer()} />}
      </Match>
      <Match when={!OWN_TABS.includes(props.tab) && statsRanking()}>
        {(answer) => (
          <RankingBody project={props.project} tab={props.tab as RankingName} answer={answer()} />
        )}
      </Match>
    </Switch>
  );
}

/** The statistics of the open project (ADR 0081): an overview of cards, and one tab per ranking.
 * Every row leads into the explorer. */
export function StatsScreen() {
  applyStatsAddress(readStatsAddress());
  createEffect(() => writeStatsAddress(statsAddress()));
  onMount(() => void refreshProjects());
  // Leaving the screen forgets the marks of the last scan (ADR 0275).
  onCleanup(statsMarks.clear);
  const project = createMemo(() => activeProject());
  const name = () => projects().find((row) => row.id === project())?.name;
  useLoading(project);
  useRankingKeys(project);
  return (
    <section class={styles.screen}>
      <HatchPattern />
      <Head name={name()} />
      <Tabs />
      <Show when={projectBusy(project())}>
        <NoticeBox text={t(I18N_KEYS.SCAN_BUSY_STATS)} />
      </Show>
      <Show when={statsFailed()}>
        <NoticeBox class={styles.failed} text={t(I18N_KEYS.STATS_FAILED)} alert={true} />
      </Show>
      <SlowLoad
        waiting={() =>
          project() !== null &&
          statsOverview() === null &&
          !statsFailed() &&
          !projectBusy(project())
        }
        class={styles.loading}
      />
      <div
        id={PANEL_ID}
        class={styles.panel}
        role={ROLE.tabpanel}
        aria-labelledby={`${TAB_ID_PREFIX}${statsTab()}`}
      >
        <Show when={project()}>{(id) => <Body project={id()} tab={statsTab()} />}</Show>
      </div>
    </section>
  );
}
