import { For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { stamp } from "../projects/format";
import { HOT_SERIES, ROLE, TEXT_ANCHOR } from "./consts";
import { hotTicks, seriesDots, seriesPoints, seriesTop, seriesY } from "./hotGeometry";
import type { SeriesDot } from "./hotGeometry";
import type { SeriesPoint } from "./types";
import styles from "./HotspotsView.module.css";

/** The time of a scan as date and time; `created` is in seconds. */
function whenOf(point: SeriesPoint): string {
  return stamp(point.created * HOT_SERIES.msPerSecond, currentLanguage());
}

/** The day of a scan, short, for the ends of the x axis. */
function dayOf(point: SeriesPoint): string {
  return new Date(point.created * HOT_SERIES.msPerSecond).toLocaleDateString(
    currentLanguage(),
    HOT_SERIES.dayOptions,
  );
}

/** What the tooltip of a scan says: when, the complexity and whether the file changed. */
function tipOf(point: SeriesPoint): string {
  if (point.complexity === null) {
    return `${whenOf(point)}: ${t(I18N_KEYS.STATS_HOT_SERIES_NEW)}`;
  }
  return t(I18N_KEYS.STATS_HOT_SERIES_TIP, {
    date: whenOf(point),
    value: point.complexity,
    change: t(point.changed ? I18N_KEYS.STATS_HOT_SERIES_CHANGED : I18N_KEYS.STATS_HOT_SERIES_SAME),
  });
}

/** Whether the dot carries its value as text: every dot of a short series, else the changed ones. */
function labelled(dot: SeriesDot, total: number): boolean {
  return dot.y !== null && (total <= HOT_SERIES.valueLabelsMax || dot.point.changed);
}

function Dot(props: { dot: SeriesDot; total: number }) {
  return (
    <Show when={props.dot.y}>
      {(y) => (
        <g>
          <title>{tipOf(props.dot.point)}</title>
          <circle
            class={props.dot.point.changed ? styles.dotChanged : styles.dot}
            cx={props.dot.x}
            cy={y()}
            r={HOT_SERIES.dotRadius}
          />
          <Show when={labelled(props.dot, props.total)}>
            <text
              class={styles.seriesValue}
              x={props.dot.x}
              y={y() - HOT_SERIES.labelGap}
              text-anchor={TEXT_ANCHOR.middle}
            >
              {props.dot.point.complexity}
            </text>
          </Show>
        </g>
      )}
    </Show>
  );
}

/** The y axis with its values and grid lines, and the x axis line. */
function SeriesAxes(props: { top: number }) {
  const floor = HOT_SERIES.height - HOT_SERIES.bottom;
  const right = HOT_SERIES.width - HOT_SERIES.right;
  return (
    <>
      <For each={hotTicks(props.top)}>
        {(tick) => (
          <>
            <line
              class={styles.grid}
              x1={HOT_SERIES.left}
              x2={right}
              y1={seriesY(tick, props.top)}
              y2={seriesY(tick, props.top)}
            />
            <text
              x={HOT_SERIES.left - HOT_SERIES.tickGap}
              y={seriesY(tick, props.top)}
              text-anchor={TEXT_ANCHOR.end}
            >
              {tick}
            </text>
          </>
        )}
      </For>
      <line class={styles.axis} x1={HOT_SERIES.left} x2={right} y1={floor} y2={floor} />
    </>
  );
}

/** The complexity of a file scan by scan: a y axis with values, a dot for every scan with the date
 * as tooltip, the value at the dot, a filled dot where the file changed, and the dates of the first
 * and the last scan under the x axis. */
export function SeriesChart(props: { points: readonly SeriesPoint[] }) {
  const dots = () => seriesDots(props.points);
  const top = () => seriesTop(props.points);
  const floor = HOT_SERIES.height - HOT_SERIES.bottom;
  const right = HOT_SERIES.width - HOT_SERIES.right;
  const first = () => props.points[0];
  const last = () => props.points[props.points.length - 1];
  return (
    <svg
      class={styles.series}
      viewBox={HOT_SERIES.viewBox}
      role={ROLE.img}
      aria-label={t(I18N_KEYS.STATS_HOT_SERIES_LABEL)}
    >
      <SeriesAxes top={top()} />
      <polyline class={styles.line} points={seriesPoints(props.points)} />
      <For each={dots()}>{(dot) => <Dot dot={dot} total={props.points.length} />}</For>
      <Show when={first()}>
        {(point) => (
          <text x={HOT_SERIES.left} y={floor + HOT_SERIES.titleGap} text-anchor={TEXT_ANCHOR.start}>
            {dayOf(point())}
          </text>
        )}
      </Show>
      <Show when={props.points.length > 1 && last()}>
        {(point) => (
          <text x={right} y={floor + HOT_SERIES.titleGap} text-anchor={TEXT_ANCHOR.end}>
            {dayOf(point())}
          </text>
        )}
      </Show>
    </svg>
  );
}
