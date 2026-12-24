// explorer-jump: a file opens its first type in the explorer through openHot
import { createMemo, For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { SidePanel as Frame, SidePanelHead } from "../../shared/layout/SidePanel";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHead } from "../../shared/table/SortHead";
import { sortedBy } from "../../shared/table/sort";
import { LinkButton, PrimaryButton } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import { Pill } from "../../shared/ui/Pill";
import { ChoiceSelect } from "../../shared/ui/ChoiceSelect";
import { LanguageSelect } from "../../shared/ui/LanguageSelect";
import { projectLanguages } from "../projects/languages";
import { setStatsLanguage, statsLanguage } from "./stats";
import { count } from "../projects/format";
import {
  HOT_CHART,
  HOT_COLUMN,
  HOT_COLUMNS,
  HOT_TABLE_KEY,
  HOT_TRENDS,
  HOT_VIEW,
  HOT_VIEW_OPTIONS,
  FOCUSABLE,
  HOT_MONTHS,
  HOT_SOURCE,
  HOT_SOURCE_OPTIONS,
  HOT_WINDOWS,
  LIMIT_DASH,
  ROLE,
  TEXT_ANCHOR,
} from "./consts";
import { baseName, bubbles, hotScale, hotTicks } from "./hotGeometry";
import type { Bubble, HotScale } from "./hotGeometry";
import {
  currentHot,
  hotGitOn,
  hotMonths,
  hotSelected,
  hotSeries,
  hotSource,
  hotSort,
  hotView,
  hotWindow,
  hotspots,
  openHot,
  selectHot,
  setHotMonths,
  setHotSource,
  setHotView,
  setHotWindow,
  sortHot,
} from "./hotspots";
import { YGrid } from "./YGrid";
import { SeriesChart } from "./SeriesChart";
import { panelWidth } from "./layout";
import { onSelectKey } from "./selectKey";
import type { HotFile, HotSource, HotView, ShownHotspots } from "./types";
import styles from "./HotspotsView.module.css";
import { bindSortToAddress } from "../../shared/table/addressSort";

const columns = createTableColumns(
  HOT_TABLE_KEY,
  HOT_COLUMNS.map((column) => column.id),
);

/** The value of a file in a column of the table; a file without a figure comes last. */
const VALUES: Record<string, (file: HotFile) => string | number | null> = {
  [HOT_COLUMN.rank]: (file) => file.rank,
  [HOT_COLUMN.changes]: (file) => file.changes,
  [HOT_COLUMN.complexity]: (file) => file.complexity,
  [HOT_COLUMN.before]: (file) => file.complexity_before,
  [HOT_COLUMN.lines]: (file) => file.loc,
  [HOT_COLUMN.trend]: (file) => file.trend,
};

function valueOf(file: HotFile, column: string): string | number | null {
  return (VALUES[column] ?? ((one: HotFile) => one.path))(file);
}

/** The time span as words: all scans so far if the chosen window reaches further back than the
 * history does, otherwise the chosen window; for Git the months. */
function spanText(scans: number, source: HotSource): string {
  if (source === HOT_SOURCE.git) {
    return t(I18N_KEYS.STATS_HOT_GIT_SPAN, { count: scans });
  }
  return scans < hotWindow()
    ? t(I18N_KEYS.STATS_HOT_SPAN_ALL, { count: scans })
    : t(I18N_KEYS.STATS_HOT_SPAN_WINDOW, { count: hotWindow() });
}

/** The choice of the period: months for the Git source, scans for the other. */
function Period(props: { source: HotSource }) {
  const git = () => props.source === HOT_SOURCE.git;
  const options = () =>
    git()
      ? HOT_MONTHS.map((count) => ({
          id: String(count),
          text: t(I18N_KEYS.STATS_HOT_GIT_WINDOW_OPTION, { count }),
        }))
      : HOT_WINDOWS.map((count) => ({
          id: String(count),
          text: t(I18N_KEYS.STATS_HOT_WINDOW_OPTION, { count }),
        }));
  return (
    <ChoiceSelect
      label={t(I18N_KEYS.STATS_HOT_WINDOW_LABEL)}
      options={options()}
      value={String(git() ? hotMonths() : hotWindow())}
      onChange={(id) => (git() ? setHotMonths(Number(id)) : setHotWindow(Number(id)))}
      ordered
    />
  );
}

/** The choice of the source, shown only while the project reads its Git history. */
function Source() {
  return (
    <Show when={hotGitOn()}>
      <ChoiceSelect
        label={t(I18N_KEYS.STATS_HOT_SOURCE_LABEL)}
        options={HOT_SOURCE_OPTIONS.map((option) => ({ id: option.id, text: t(option.label) }))}
        value={hotSource()}
        onChange={(id) => setHotSource(id as HotSource)}
      />
    </Show>
  );
}

function Bar(props: { project: number; source: HotSource }) {
  return (
    <div class={styles.bar}>
      <Source />
      <Period source={props.source} />
      <LanguageSelect
        languages={projectLanguages(props.project)}
        value={statsLanguage()}
        onChange={setStatsLanguage}
      />
      <ChoiceSelect
        label={t(I18N_KEYS.STATS_HOT_VIEW_LABEL)}
        options={HOT_VIEW_OPTIONS.map((option) => ({ id: option.id, text: t(option.label) }))}
        value={hotView()}
        onChange={(id) => setHotView(id as HotView)}
      />
    </div>
  );
}

function YAxis(props: { scale: HotScale }) {
  const right = HOT_CHART.width - HOT_CHART.right;
  return (
    <YGrid
      ticks={hotTicks(props.scale.maxY)}
      y={props.scale.y}
      left={HOT_CHART.left}
      right={right}
      labelX={HOT_CHART.left - HOT_CHART.labelGap}
      class={styles.grid}
    />
  );
}

function Axes(props: { scale: HotScale; scans: number; source: HotSource }) {
  const floor = HOT_CHART.height - HOT_CHART.bottom;
  const right = HOT_CHART.width - HOT_CHART.right;
  return (
    <>
      <YAxis scale={props.scale} />
      <For each={hotTicks(props.scale.maxX)}>
        {(tick) => (
          <text
            x={props.scale.x(tick)}
            y={floor + HOT_CHART.tickGap}
            text-anchor={TEXT_ANCHOR.middle}
          >
            {tick}
          </text>
        )}
      </For>
      <line class={styles.axis} x1={HOT_CHART.left} x2={right} y1={floor} y2={floor} />
      <text x={right} y={floor + HOT_CHART.titleGap} text-anchor={TEXT_ANCHOR.end}>
        {t(I18N_KEYS.STATS_HOT_AXIS_X, { span: spanText(props.scans, props.source) })}
      </text>
      <text x={HOT_CHART.left} y={HOT_CHART.top - HOT_CHART.labelGap}>
        {t(I18N_KEYS.STATS_HOT_AXIS_Y)}
      </text>
    </>
  );
}

/** The red field right of the change limit and above the complexity limit, with its dashed edges. */
function Zone(props: { scale: HotScale; limits: [number, number] }) {
  const edge = () => props.scale.x(props.limits[0]);
  const top = () => props.scale.y(props.limits[1]);
  const right = HOT_CHART.width - HOT_CHART.right;
  return (
    <>
      <rect
        class={styles.zone}
        x={edge()}
        y={HOT_CHART.top}
        width={right - edge()}
        height={top() - HOT_CHART.top}
      />
      <line
        class={styles.limit}
        x1={edge()}
        x2={edge()}
        y1={HOT_CHART.top}
        y2={HOT_CHART.height - HOT_CHART.bottom}
        stroke-dasharray={LIMIT_DASH}
      />
      <line
        class={styles.limit}
        x1={HOT_CHART.left}
        x2={right}
        y1={top()}
        y2={top()}
        stroke-dasharray={LIMIT_DASH}
      />
      <text
        class={styles.zoneText}
        x={right - HOT_CHART.zoneLabelGap}
        y={HOT_CHART.top + HOT_CHART.tickGap}
        text-anchor={TEXT_ANCHOR.end}
      >
        {t(I18N_KEYS.STATS_HOT_ZONE)}
      </text>
    </>
  );
}

/** The sentence that names a file with its numbers, for the tooltip and the reader of the screen. */
function pointText(file: HotFile): string {
  return t(I18N_KEYS.STATS_HOT_POINT, {
    path: file.path,
    changes: file.changes,
    complexity: file.complexity,
    lines: file.loc,
  });
}

function BubbleMark(props: { bubble: Bubble; project: number }) {
  const file = () => props.bubble.file;
  const select = () => selectHot(props.project, file().path);
  return (
    <g
      role={ROLE.button}
      tabindex={FOCUSABLE}
      aria-pressed={file().path === hotSelected()}
      aria-label={pointText(file())}
      onClick={select}
      onKeyDown={(event) => onSelectKey(event, select)}
    >
      <title>{pointText(file())}</title>
      <circle
        class={cx(
          styles.bubble,
          file().hot && styles.hot,
          file().path === hotSelected() && styles.chosen,
        )}
        cx={props.bubble.x}
        cy={props.bubble.y}
        r={props.bubble.radius}
      />
      <Show when={props.bubble.named}>
        <text
          class={styles.name}
          x={props.bubble.x + props.bubble.radius + HOT_CHART.nameGap}
          y={props.bubble.y}
        >
          {baseName(file().path)}
        </text>
      </Show>
    </g>
  );
}

function HotMap(props: { answer: ShownHotspots; project: number }) {
  const limits = (): [number, number] => [props.answer.change_limit, props.answer.complexity_limit];
  const scale = createMemo(() => hotScale(props.answer.files, limits()));
  return (
    <svg
      class={styles.chart}
      viewBox={HOT_CHART.viewBox}
      role={ROLE.group}
      aria-label={t(I18N_KEYS.STATS_HOT_CHART_LABEL)}
    >
      <Zone scale={scale()} limits={limits()} />
      <Axes scale={scale()} scans={props.answer.scans} source={props.answer.source} />
      <For each={bubbles(props.answer.files, scale())}>
        {(bubble) => <BubbleMark bubble={bubble} project={props.project} />}
      </For>
    </svg>
  );
}

/** The name of a file: the only link of the row. Without a type the explorer cannot open it, so
 * the name is greyed out and says why. */
function NameCell(props: { file: HotFile }) {
  const none = () => props.file.first_type === null;
  return (
    <td class={styles.path} title={props.file.path}>
      <LinkButton
        disabled={none()}
        title={none() ? t(I18N_KEYS.STATS_HOT_NO_TYPE) : t(I18N_KEYS.STATS_HOT_OPEN_EXPLORER)}
        onClick={(event) => {
          event.stopPropagation();
          openHot(props.file);
        }}
      >
        {props.file.path}
      </LinkButton>
    </td>
  );
}

function TableRow(props: { file: HotFile; project: number }) {
  const trend = () => (props.file.trend === null ? null : HOT_TRENDS[props.file.trend]);
  return (
    <tr
      class={cx(props.file.path === hotSelected() && styles.selected)}
      tabindex={FOCUSABLE}
      aria-current={props.file.path === hotSelected()}
      onClick={() => selectHot(props.project, props.file.path)}
      onKeyDown={(event) => {
        if (event.target === event.currentTarget) {
          onSelectKey(event, () => selectHot(props.project, props.file.path));
        }
      }}
    >
      <td class={styles.num}>{props.file.rank}</td>
      <NameCell file={props.file} />
      <td class={styles.num}>{props.file.changes}</td>
      <td class={styles.num}>{props.file.complexity}</td>
      <td class={styles.num}>{props.file.complexity_before ?? t(I18N_KEYS.STATS_VALUE_MISSING)}</td>
      <td class={styles.num}>{count(props.file.loc, currentLanguage())}</td>
      <td>
        <Show when={trend()}>{(entry) => <Pill tone={entry().tone}>{t(entry().label)}</Pill>}</Show>
      </td>
    </tr>
  );
}

function Table(props: { answer: ShownHotspots; project: number }) {
  bindSortToAddress(HOT_TABLE_KEY, hotSort, sortHot);
  const shown = () => sortedBy(props.answer.files, hotSort(), valueOf, currentLanguage());
  return (
    <table
      class={styles.table}
      {...columns.attrs()}
      aria-label={t(I18N_KEYS.STATS_HOT_TABLE_LABEL)}
    >
      <ColumnWidths columns={columns} />
      <thead>
        <tr>
          <For each={HOT_COLUMNS}>
            {(column) => (
              <SortHead
                columns={columns}
                id={column.id}
                label={t(column.label)}
                sort={hotSort()}
                numeric={column.number}
                onSort={sortHot}
              />
            )}
          </For>
        </tr>
      </thead>
      <tbody>
        <For each={shown()}>{(file) => <TableRow file={file} project={props.project} />}</For>
      </tbody>
    </table>
  );
}

function Stat(props: { value: string; label: string }) {
  return (
    <div class={styles.stat}>
      <div class={styles.statNumber}>{props.value}</div>
      <div class={styles.statLabel}>{props.label}</div>
    </div>
  );
}

/** The complexity of the file over the scans as a line, with a mark under it for every scan in
 * which the file changed. */
function Series() {
  return (
    <Show when={hotSeries()}>
      {(series) => (
        <div>
          <div class={styles.statLabel}>{t(I18N_KEYS.STATS_HOT_SERIES_TITLE)}</div>
          <SeriesChart points={series().points} />
          <div class={styles.statLabel}>{t(I18N_KEYS.STATS_HOT_SERIES_CHANGES)}</div>
        </div>
      )}
    </Show>
  );
}

function DetailStats(props: { file: HotFile; scans: number; total: number; source: HotSource }) {
  return (
    <div class={styles.stats}>
      <Stat
        value={String(props.file.changes)}
        label={
          props.source === HOT_SOURCE.git
            ? t(I18N_KEYS.STATS_HOT_GIT_DETAIL_CHANGES, { months: props.scans })
            : t(I18N_KEYS.STATS_HOT_DETAIL_CHANGES, { scans: props.scans })
        }
      />
      <Stat
        value={String(props.file.complexity)}
        label={
          props.file.complexity_before === null
            ? t(I18N_KEYS.STATS_HOT_DETAIL_COMPLEXITY_NEW)
            : t(I18N_KEYS.STATS_HOT_DETAIL_COMPLEXITY, { before: props.file.complexity_before })
        }
      />
      <Stat
        value={count(props.file.loc, currentLanguage())}
        label={t(I18N_KEYS.STATS_HOT_DETAIL_LINES)}
      />
      <Stat
        value={String(props.file.rank)}
        label={t(I18N_KEYS.STATS_HOT_DETAIL_RANK, { rank: props.file.rank, total: props.total })}
      />
    </div>
  );
}

function Details(props: { file: HotFile; scans: number; total: number; source: HotSource }) {
  const trend = () => (props.file.trend === null ? null : HOT_TRENDS[props.file.trend]);
  return (
    <>
      <SidePanelHead title={baseName(props.file.path)} code />
      <div class={styles.path}>{props.file.path}</div>
      <Show when={trend()}>
        {(entry) => (
          <div>
            <Pill tone={entry().tone}>{t(entry().label)}</Pill>
          </div>
        )}
      </Show>
      <DetailStats {...props} />
      <Show when={props.file.hot}>
        <p class={styles.note}>{t(I18N_KEYS.STATS_HOT_DETAIL_HOT)}</p>
      </Show>
      <Series />
      <Show
        when={props.file.first_type !== null}
        fallback={<p class={styles.note}>{t(I18N_KEYS.STATS_HOT_NO_TYPE)}</p>}
      >
        <PrimaryButton onClick={() => openHot(props.file)}>
          {t(I18N_KEYS.STATS_HOT_OPEN_EXPLORER)}
        </PrimaryButton>
      </Show>
      <p class={styles.note}>
        {t(
          props.source === HOT_SOURCE.git ? I18N_KEYS.STATS_HOT_GIT_NOTE : I18N_KEYS.STATS_HOT_NOTE,
        )}
      </p>
    </>
  );
}

function Panel(props: { answer: ShownHotspots }) {
  return (
    <Frame pane={panelWidth} label={t(I18N_KEYS.STATS_HOT_DETAIL_TITLE)} sticky>
      <Show
        when={currentHot()}
        fallback={<p class={styles.note}>{t(I18N_KEYS.STATS_HOT_DETAIL_SELECT)}</p>}
      >
        {(file) => (
          <Details
            file={file()}
            scans={props.answer.scans}
            total={props.answer.total}
            source={props.answer.source}
          />
        )}
      </Show>
    </Frame>
  );
}

/** The card with the picture or the table and the line that says how many files it shows. */
function Card(props: { project: number; answer: ShownHotspots }) {
  return (
    <div class={styles.card}>
      <Show
        when={hotView() === HOT_VIEW.map}
        fallback={<Table answer={props.answer} project={props.project} />}
      >
        <HotMap answer={props.answer} project={props.project} />
      </Show>
      <p class={styles.shown}>
        {t(I18N_KEYS.STATS_HOT_SHOWN, {
          shown: props.answer.files.length,
          total: props.answer.total,
        })}
      </p>
    </div>
  );
}

/** The hotspots of a project (ADR 0194, mock 80): how often a file changed against how complex it
 * is, as a picture or a table, with the details of the chosen file beside it. */
export function HotspotsView(props: { project: number; answer: ShownHotspots }) {
  return (
    <>
      <p class={styles.subtitle}>
        {props.answer.source === HOT_SOURCE.git
          ? t(I18N_KEYS.STATS_HOT_GIT_SUBTITLE, {
              span: spanText(props.answer.scans, props.answer.source),
            })
          : t(I18N_KEYS.STATS_HOT_SUBTITLE, {
              span: spanText(props.answer.scans, props.answer.source),
            })}
      </p>
      <Bar project={props.project} source={props.answer.source} />
      <Show
        when={props.answer.enough}
        fallback={
          <p class={styles.empty} role={ROLE.status}>
            {t(I18N_KEYS.STATS_HOT_TOO_FEW, {
              scans: props.answer.scans,
              needed: props.answer.min_scans,
            })}
          </p>
        }
      >
        <Show
          when={props.answer.files.length > 0}
          fallback={<p class={styles.empty}>{t(I18N_KEYS.STATS_HOT_EMPTY)}</p>}
        >
          <div class={styles.split}>
            <Card project={props.project} answer={props.answer} />
            <Panel answer={props.answer} />
          </div>
        </Show>
      </Show>
    </>
  );
}
