// explorer-jump: a file opens its first type in the explorer through openHot
import { createMemo, For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { SidePanel as Frame, SidePanelHead } from "../../shared/layout/SidePanel";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths, ResizableTh } from "../../shared/table/ResizableHead";
import { SortHead } from "../../shared/table/SortHead";
import { sortedBy } from "../../shared/table/sort";
import { LinkButton, PrimaryButton } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import { Pill } from "../../shared/ui/Pill";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import { count } from "../projects/format";
import {
  HOT_CHART,
  HOT_COLUMN,
  HOT_COLUMNS,
  HOT_SERIES,
  HOT_TABLE_KEY,
  HOT_TRENDS,
  HOT_VIEW_OPTIONS,
  FOCUSABLE,
  HOT_WINDOWS,
  KEY,
  LIMIT_DASH,
  ROLE,
  TEXT_ANCHOR,
} from "./consts";
import { baseName, bubbles, changeMarks, hotScale, hotTicks, seriesPoints } from "./hotGeometry";
import type { Bubble, HotScale } from "./hotGeometry";
import {
  currentHot,
  hotSelected,
  hotSeries,
  hotSort,
  hotView,
  hotWindow,
  hotspots,
  openHot,
  selectHot,
  setHotView,
  setHotWindow,
  sortHot,
} from "./hotspots";
import { panelWidth } from "./layout";
import type { HotFile, HotspotsAnswer, HotView } from "./types";
import styles from "./HotspotsView.module.css";

/** Selects with Enter or the space key, as a click does. */
function onSelectKey(event: KeyboardEvent, select: () => void): void {
  if (event.key === KEY.open || event.key === KEY.space) {
    event.preventDefault();
    select();
  }
}

const columns = createTableColumns(HOT_TABLE_KEY, [
  HOT_COLUMN.rank,
  ...HOT_COLUMNS.map((column) => column.id),
]);

/** The value of a file in a column of the table; a file without a figure comes last. */
function valueOf(file: HotFile, column: string): string | number | null {
  switch (column) {
    case HOT_COLUMN.changes:
      return file.changes;
    case HOT_COLUMN.complexity:
      return file.complexity;
    case HOT_COLUMN.before:
      return file.complexity_before;
    case HOT_COLUMN.lines:
      return file.loc;
    case HOT_COLUMN.trend:
      return file.trend;
    default:
      return file.path;
  }
}

function Bar() {
  const windows = HOT_WINDOWS.map((scans) => ({
    id: String(scans),
    text: t(I18N_KEYS.STATS_HOT_WINDOW_OPTION, { count: scans }),
  }));
  return (
    <div class={styles.bar}>
      <div class={styles.field}>
        <span class={styles.label}>{t(I18N_KEYS.STATS_HOT_WINDOW_LABEL)}</span>
        <ToggleGroup
          label={t(I18N_KEYS.STATS_HOT_WINDOW_LABEL)}
          options={windows}
          value={String(hotWindow())}
          onChange={(id) => setHotWindow(Number(id))}
        />
      </div>
      <div class={styles.field}>
        <span class={styles.label}>{t(I18N_KEYS.STATS_HOT_VIEW_LABEL)}</span>
        <ToggleGroup
          label={t(I18N_KEYS.STATS_HOT_VIEW_LABEL)}
          options={HOT_VIEW_OPTIONS.map((option) => ({ id: option.id, text: t(option.label) }))}
          value={hotView()}
          onChange={(id) => setHotView(id as HotView)}
        />
      </div>
    </div>
  );
}

function YAxis(props: { scale: HotScale }) {
  const right = HOT_CHART.width - HOT_CHART.right;
  return (
    <For each={hotTicks(props.scale.maxY)}>
      {(tick) => (
        <>
          <line
            class={styles.grid}
            x1={HOT_CHART.left}
            x2={right}
            y1={props.scale.y(tick)}
            y2={props.scale.y(tick)}
          />
          <text
            x={HOT_CHART.left - HOT_CHART.labelGap}
            y={props.scale.y(tick)}
            text-anchor={TEXT_ANCHOR.end}
          >
            {tick}
          </text>
        </>
      )}
    </For>
  );
}

function Axes(props: { scale: HotScale; scans: number }) {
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
        {t(I18N_KEYS.STATS_HOT_AXIS_X, { scans: props.scans })}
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

function HotMap(props: { answer: HotspotsAnswer; project: number }) {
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
      <Axes scale={scale()} scans={props.answer.scans} />
      <For each={bubbles(props.answer.files, scale())}>
        {(bubble) => <BubbleMark bubble={bubble} project={props.project} />}
      </For>
    </svg>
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
      <td class={styles.rank}>{props.file.rank}</td>
      <td class={styles.path} title={props.file.path}>
        <Show when={props.file.first_type !== null} fallback={props.file.path}>
          <LinkButton
            title={t(I18N_KEYS.STATS_HOT_OPEN_EXPLORER)}
            onClick={(event) => {
              event.stopPropagation();
              openHot(props.file);
            }}
          >
            {props.file.path}
          </LinkButton>
        </Show>
      </td>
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

function Table(props: { answer: HotspotsAnswer; project: number }) {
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
          <ResizableTh
            columns={columns}
            id={HOT_COLUMN.rank}
            name={t(I18N_KEYS.STATS_HOT_COL_RANK)}
          >
            {t(I18N_KEYS.STATS_HOT_COL_RANK)}
          </ResizableTh>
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
          <svg
            class={styles.series}
            viewBox={HOT_SERIES.viewBox}
            role={ROLE.img}
            aria-label={t(I18N_KEYS.STATS_HOT_SERIES_LABEL)}
          >
            <polyline class={styles.line} points={seriesPoints(series().points)} />
            <For each={changeMarks(series().points)}>
              {(x) => (
                <line
                  class={styles.mark}
                  x1={x}
                  x2={x}
                  y1={HOT_SERIES.height - HOT_SERIES.tick}
                  y2={HOT_SERIES.height}
                />
              )}
            </For>
          </svg>
          <div class={styles.statLabel}>{t(I18N_KEYS.STATS_HOT_SERIES_CHANGES)}</div>
        </div>
      )}
    </Show>
  );
}

function DetailStats(props: { file: HotFile; scans: number; total: number }) {
  return (
    <div class={styles.stats}>
      <Stat
        value={String(props.file.changes)}
        label={t(I18N_KEYS.STATS_HOT_DETAIL_CHANGES, { scans: props.scans })}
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

function Details(props: { file: HotFile; scans: number; total: number }) {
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
      <p class={styles.note}>{t(I18N_KEYS.STATS_HOT_NOTE)}</p>
    </>
  );
}

function Panel(props: { answer: HotspotsAnswer }) {
  return (
    <Frame pane={panelWidth} label={t(I18N_KEYS.STATS_HOT_DETAIL_TITLE)} sticky>
      <Show
        when={currentHot()}
        fallback={<p class={styles.note}>{t(I18N_KEYS.STATS_HOT_DETAIL_SELECT)}</p>}
      >
        {(file) => <Details file={file()} scans={props.answer.scans} total={props.answer.total} />}
      </Show>
    </Frame>
  );
}

/** The card with the picture or the table and the line that says how many files it shows. */
function Card(props: { project: number; answer: HotspotsAnswer }) {
  return (
    <div class={styles.card}>
      <Show
        when={hotView() === "map"}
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
export function HotspotsView(props: { project: number; answer: HotspotsAnswer }) {
  return (
    <>
      <p class={styles.subtitle}>
        {t(I18N_KEYS.STATS_HOT_SUBTITLE, { scans: props.answer.scans })}
      </p>
      <Bar />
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
