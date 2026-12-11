import { createMemo, createSignal, For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import { stamp } from "../projects/format";
import { useSizeReport } from "../graph/useSizeReport";
import {
  CLIP,
  DOT_LIMIT,
  LAST,
  MARKER_LABEL_WIDTH,
  MARKER_LEVELS,
  MARKER_RULES,
  PLOT,
  SECONDS_TO_MS,
  ROLE_IMAGE,
  TEXT_ANCHOR,
} from "./consts";
import {
  clampView,
  innerWidth,
  pathOf,
  spanOf,
  ticksOf,
  type Span,
  type TimeView,
  xOf,
  yOf,
  zoomAt,
} from "./geometry";
import { useTimeNavigation } from "./useTimeNavigation";
import type { Marker, SeriesPoint } from "./types";
import styles from "./DriftChart.module.css";

/** One line of a chart: its name for the legend, its colour class and its points. */
export interface ChartLine {
  name: string;
  tone: string;
  points: readonly SeriesPoint[];
}

function markerName(marker: Marker): string {
  return marker.kind === MARKER_RULES
    ? t(I18N_KEYS.DRIFT_MARK_RULES)
    : marker.program_version === null
      ? t(I18N_KEYS.DRIFT_MARK_VERSION_UNKNOWN)
      : t(I18N_KEYS.DRIFT_MARK_VERSION, { version: marker.program_version });
}

/** The level of each label so that two labels do not write over each other: a label that would
 * touch the one before goes one level down; with no level left it is left out (`null`) and keeps
 * its dashed line and its tooltip. */
function levelsOf(places: readonly number[]): (number | null)[] {
  const ends: number[] = new Array<number>(MARKER_LEVELS).fill(Number.NEGATIVE_INFINITY);
  return places.map((place) => {
    const level = ends.findIndex((end) => end <= place);
    if (level < 0) {
      return null;
    }
    ends[level] = place + MARKER_LABEL_WIDTH;
    return level;
  });
}

function Marks(props: {
  markers: readonly Marker[];
  place: (at: number) => number;
  width: number;
}) {
  const left = () => PLOT.left;
  const right = () => props.width - PLOT.right;
  const visible = () =>
    props.markers
      .map((marker) => ({ marker, x: props.place(marker.at) }))
      .filter((mark) => mark.x >= left() && mark.x <= right());
  const levels = createMemo(() => levelsOf(visible().map((mark) => mark.x)));
  return (
    <For each={visible()}>
      {(mark, index) => (
        <g>
          <title>{markerName(mark.marker)}</title>
          <line
            class={styles.marker}
            x1={mark.x}
            x2={mark.x}
            y1={PLOT.top}
            y2={PLOT.height - PLOT.bottom}
          />
          <Show when={levels()[index()] !== null}>
            <text
              class={styles.markerText}
              x={mark.x + PLOT.labelGap}
              y={PLOT.top - PLOT.labelGap - (levels()[index()] ?? 0) * PLOT.markerLabelStep}
            >
              {markerName(mark.marker)}
            </text>
          </Show>
        </g>
      )}
    </For>
  );
}

function Axis(props: { ticks: number[]; top: number; width: number }) {
  return (
    <For each={props.ticks}>
      {(tick) => (
        <g>
          <line
            class={styles.grid}
            x1={PLOT.left}
            x2={props.width - PLOT.right}
            y1={yOf(tick, props.top)}
            y2={yOf(tick, props.top)}
          />
          <text
            class={styles.tick}
            x={PLOT.left - PLOT.tickGap}
            y={yOf(tick, props.top) + PLOT.labelGap}
            text-anchor={TEXT_ANCHOR.end}
          >
            {tick}
          </text>
        </g>
      )}
    </For>
  );
}

function Dots(props: { line: ChartLine; x: (at: number) => number; y: (value: number) => number }) {
  return (
    <Show when={props.line.points.length <= DOT_LIMIT}>
      <For each={props.line.points}>
        {(point) => (
          <Show when={point.value !== null}>
            <circle
              class={cx(styles.dot, styles[props.line.tone])}
              cx={props.x(point.at)}
              cy={props.y(point.value ?? 0)}
              r={PLOT.dotRadius}
            >
              <title>
                {t(I18N_KEYS.DRIFT_POINT_TITLE, {
                  time: stamp(point.at * SECONDS_TO_MS, currentLanguage()),
                  value: point.value ?? 0,
                })}
              </title>
            </circle>
          </Show>
        )}
      </For>
    </Show>
  );
}

function Legend(props: { lines: readonly ChartLine[] }) {
  return (
    <ul class={styles.legend} aria-label={t(I18N_KEYS.DRIFT_LEGEND_LABEL)}>
      <For each={props.lines}>
        {(line) => (
          <li>
            <span class={cx(styles.sample, styles[line.tone])} /> {line.name}
          </li>
        )}
      </For>
    </ul>
  );
}

/** The state of one chart: its width, the view of the time axis and the scales. */
function useChart(props: { lines: readonly ChartLine[]; span?: Span | undefined }) {
  const [size, setSize] = createSignal({ width: PLOT.minWidth, height: PLOT.height });
  const [view, setView] = createSignal<TimeView>({ zoom: 1, offset: 0 });
  const width = () => Math.max(PLOT.minWidth, size().width);
  const span = () => props.span ?? spanOf(props.lines.map((line) => line.points));
  const ticks = () => ticksOf(props.lines.map((line) => line.points));
  const top = () => ticks().at(LAST) ?? 1;
  return {
    setSize,
    view,
    setView,
    width,
    ticks,
    top,
    x: (at: number) => xOf(at, span(), width(), view()),
    y: (value: number) => yOf(value, top()),
  };
}

function Lines(props: { lines: readonly ChartLine[]; chart: ReturnType<typeof useChart> }) {
  return (
    <For each={props.lines}>
      {(line) => (
        <g>
          <path
            class={cx(styles.line, styles[line.tone])}
            d={pathOf(line.points, props.chart.x, props.chart.y)}
          />
          <Dots line={line} x={props.chart.x} y={props.chart.y} />
        </g>
      )}
    </For>
  );
}

/** The drawing of a chart: grid, markers and lines, cut at the edge of the plot. */
function Drawing(props: {
  title: string;
  lines: readonly ChartLine[];
  markers: readonly Marker[];
  chart: ReturnType<typeof useChart>;
}) {
  const clip = () => `${props.title}${CLIP.suffix}`;
  const chart = props.chart;
  return (
    <svg
      class={styles.chart}
      width={chart.width()}
      height={PLOT.height}
      role={ROLE_IMAGE}
      aria-label={t(I18N_KEYS.DRIFT_CHART_LABEL, { name: props.title })}
    >
      <defs>
        <clipPath id={clip()}>
          <rect
            x={PLOT.left}
            y={0}
            width={innerWidth(chart.width())}
            height={PLOT.height - PLOT.bottom}
          />
        </clipPath>
      </defs>
      <Axis ticks={chart.ticks()} top={chart.top()} width={chart.width()} />
      <g clip-path={`${CLIP.open}${clip()}${CLIP.close}`}>
        <Marks markers={props.markers} place={chart.x} width={chart.width()} />
        <Lines lines={props.lines} chart={chart} />
      </g>
    </svg>
  );
}

function Head(props: { title: string; chart: ReturnType<typeof useChart> }) {
  return (
    <header class={styles.head}>
      <h2>{props.title}</h2>
      <Button
        small
        disabled={props.chart.view().zoom === 1}
        onClick={() => props.chart.setView({ zoom: 1, offset: 0 })}
      >
        {t(I18N_KEYS.DRIFT_FIT)}
      </Button>
    </header>
  );
}

/** A line chart over the time of the scans (ADR 0219): the wheel zooms the time axis around the
 * pointer, a drag moves it, "Fit" shows all again. The legend stands under the drawing, the labels
 * of the markers are staggered so that they never overlap. */
export function DriftChart(props: {
  title: string;
  lines: readonly ChartLine[];
  markers: readonly Marker[];
  /** The time span of all charts, so that they run side by side. */
  span?: Span;
}) {
  let area: HTMLDivElement | undefined;
  const chart = useChart(props);
  useSizeReport(() => area, chart.setSize);
  const navigation = useTimeNavigation(
    () => area,
    chart.view,
    (next) => chart.setView(clampView(next, chart.width())),
    (notches, at) => chart.setView(zoomAt(chart.view(), notches, at - PLOT.left, chart.width())),
  );
  return (
    <section class={styles.card}>
      <Head title={props.title} chart={chart} />
      <div
        ref={area}
        class={cx(styles.area, navigation.grabbing() && styles.grab)}
        title={t(I18N_KEYS.DRIFT_HINT)}
        onPointerDown={navigation.start}
        onPointerMove={navigation.move}
        onPointerUp={navigation.stop}
        onPointerCancel={navigation.stop}
      >
        <Drawing title={props.title} lines={props.lines} markers={props.markers} chart={chart} />
      </div>
      <Legend lines={props.lines} />
    </section>
  );
}
