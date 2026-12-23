import { createEffect, createMemo, For, on, onCleanup, Show } from "solid-js";
import { useLiveRefresh } from "../../shared/live/refresh";
import { t } from "../../shared/i18n/i18n";
import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { ChoiceSelect } from "../../shared/ui/ChoiceSelect";
import type { ChoiceOption } from "../../shared/ui/ChoiceSelect";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import { projects, refreshProjects } from "../projects/projects";
import {
  CHART,
  FIGURE,
  type WindowChoice,
  CHART_TITLE,
  GROUP_OPTIONS,
  LINE,
  MARKER_OPTIONS,
  ROLE_STATUS,
  WINDOW_OPTIONS,
} from "./consts";
import { DriftChart } from "./DriftChart";
import type { ChartLine } from "./DriftChart";
import { DriftTable } from "./DriftTable";
import {
  driftApart,
  driftFailure,
  driftGrouping,
  driftMarkers,
  driftReport,
  driftWindow,
  loadDrift,
  resetDrift,
  setDriftApart,
  setDriftGrouping,
  setDriftMarkers,
  setDriftWindow,
} from "./drift";
import { shownMarkers, spanOf } from "./geometry";
import type { DriftReport, Figure, Grouping, MarkerChoice, SeriesPoint } from "./types";
import styles from "./DriftScreen.module.css";

function options<Id extends string>(list: readonly { id: Id; text: string }[]): ChoiceOption<Id>[] {
  return list.map((option) => ({ id: option.id, text: t(option.text as MessageKey) }));
}

function Bar() {
  return (
    <div class={styles.bar}>
      <ChoiceSelect<WindowChoice>
        label={t(I18N_KEYS.DRIFT_WINDOW_LABEL)}
        options={options(WINDOW_OPTIONS)}
        value={driftWindow()}
        onChange={setDriftWindow}
        ordered
      />
      <ChoiceSelect<Grouping>
        label={t(I18N_KEYS.DRIFT_GROUP_LABEL)}
        options={options(GROUP_OPTIONS)}
        value={driftGrouping()}
        onChange={setDriftGrouping}
        ordered
      />
      <ChoiceSelect<MarkerChoice>
        label={t(I18N_KEYS.DRIFT_MARKERS_LABEL)}
        options={options(MARKER_OPTIONS)}
        value={driftMarkers()}
        onChange={setDriftMarkers}
        ordered
      />
      <ToggleSwitch checked={driftApart()} onChange={setDriftApart}>
        {t(I18N_KEYS.DRIFT_LEGACY_SWITCH)}
      </ToggleSwitch>
    </div>
  );
}

function pointsOf(report: DriftReport, figure: Figure): readonly SeriesPoint[] {
  return report.series.find((series) => series.figure === figure)?.points ?? [];
}

/** The sum of two series point by point; a point is empty if one of them is. */
function summed(first: readonly SeriesPoint[], second: readonly SeriesPoint[]): SeriesPoint[] {
  return first.map((point, index) => {
    const other = second[index]?.value ?? null;
    return {
      at: point.at,
      value: point.value === null || other === null ? null : point.value + other,
    };
  });
}

/** The lines of a chart: the layer violations are one line for all, or two lines (new and old
 * burdens) with the switch. */
function linesOf(report: DriftReport, chart: string, apart: boolean): ChartLine[] {
  if (chart === CHART.cycles) {
    return [
      {
        name: t(I18N_KEYS.DRIFT_CHART_CYCLES),
        tone: LINE.first,
        points: pointsOf(report, FIGURE.cycles),
      },
    ];
  }
  if (chart === CHART.coupling) {
    return [
      {
        name: t(I18N_KEYS.DRIFT_CHART_COUPLING),
        tone: LINE.first,
        points: pointsOf(report, FIGURE.coupling),
      },
    ];
  }
  const fresh = pointsOf(report, FIGURE.layerNew);
  const old = pointsOf(report, FIGURE.layerOld);
  return apart
    ? [
        { name: t(I18N_KEYS.DRIFT_LINE_NEW), tone: LINE.first, points: fresh },
        { name: t(I18N_KEYS.DRIFT_LINE_OLD), tone: LINE.second, points: old },
      ]
    : [{ name: t(I18N_KEYS.DRIFT_LINE_ALL), tone: LINE.first, points: summed(fresh, old) }];
}

function Charts(props: { report: DriftReport }) {
  const markers = () => shownMarkers(props.report.markers, driftMarkers());
  const span = () => spanOf(props.report.series.map((series) => series.points));
  return (
    <div class={styles.charts}>
      <For each={Object.values(CHART)}>
        {(chart) => (
          <DriftChart
            title={t(CHART_TITLE[chart] as MessageKey)}
            lines={linesOf(props.report, chart, driftApart())}
            markers={markers()}
            span={span()}
          />
        )}
      </For>
    </div>
  );
}

/** Reads the drift when the project, the window or the grouping changes, and again when a scan
 * ends while the screen is open. */
function useDriftLoading(project: () => number | null): void {
  createEffect(
    on([project, driftWindow, driftGrouping], ([id]) => {
      if (id !== null) {
        void loadDrift(id);
      }
    }),
  );
  useLiveRefresh(project, (id) => loadDrift(id, true));
}

/** The architecture drift of the open project (ADR 0219): charts of the layer violations, the
 * cycles and the coupling from scan to scan with markers for a new program version and for changed
 * rules, and a table of the figures now, 30 days and 6 months ago. */
export function DriftScreen() {
  const project = createMemo(() => activeProject());
  const name = () => projects().find((row) => row.id === project())?.name;
  void refreshProjects();
  useDriftLoading(project);
  onCleanup(resetDrift);
  return (
    <section class={styles.screen}>
      <div class={styles.head}>
        <h1>{t(I18N_KEYS.DRIFT_TITLE)}</h1>
        <span class={styles.meta}>{name()}</span>
      </div>
      <p class={styles.subtitle}>{t(I18N_KEYS.DRIFT_SUBTITLE)}</p>
      <LoadFailure failure={driftFailure()} fallback={I18N_KEYS.DRIFT_FAILED} />
      <Bar />
      <Show when={driftReport()}>
        {(report) => (
          <Show
            when={report().scans > 0}
            fallback={
              <p class={styles.empty} role={ROLE_STATUS}>
                {t(I18N_KEYS.DRIFT_EMPTY)}
              </p>
            }
          >
            <Charts report={report()} />
            <DriftTable rows={report().rows} />
            <p class={styles.note}>{t(I18N_KEYS.DRIFT_NOTE)}</p>
          </Show>
        )}
      </Show>
    </section>
  );
}
