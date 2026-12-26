import { codelessText } from "../../shared/api/failure";
import { createEffect, For, Match, on, onCleanup, Show, Switch } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { moveAlongTabs } from "../../shared/keys/tabs";
import { onBeforeNavigate } from "../../app/router";
import { saveWhenScrollIdle } from "../../shared/navigation/scrollSave";
import {
  peekView,
  readScrolls,
  restoreScrolls,
  viewIfCurrent,
  type ViewMemory,
  writeView,
} from "../../shared/navigation/screenState";
import { activeProject } from "../../shared/project/active";
import { useLiveRefresh } from "../../shared/live/refresh";
import { cx } from "../../shared/ui/cx";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { BareButton } from "../../shared/ui/Button";
import {
  changeAnswer,
  changeFailure,
  changeNoBase,
  changeMetrics,
  changeMetricsFailure,
  changeMetricsMetric,
  changePicked,
  changeReading,
  changeRowKey,
  changeScans,
  changeTab,
  enterChange,
  loadChange,
  newestSnapshot,
  refreshChange,
  reloadForFilter,
  reloadMetricsForSort,
  resetChange,
  selectChangeRow,
  showChangeTab,
} from "./change";
import { readChangeAddress, writeChangeAddress, type ChangeView } from "./address";
import { compareOrder, impactOrder, METRICS_ORDER } from "./order";
import { impactRows } from "./rows";
import { clearJump } from "./jump";
import { JumpMissing } from "./JumpMissing";
import { CompareTab } from "./CompareTab";
import { CopyMarkdown } from "./CopyMarkdown";
import {
  COMMAND,
  METRIC_ALL,
  FILTER_DELAY_MS,
  MIN_SCANS,
  PANEL_ID,
  ROLE,
  TAB,
  TAB_ID_PREFIX,
  TAB_STOP,
  TABS,
  VIEW_NAME,
} from "./consts";
import { changeFilter } from "./filter";
import { ImpactTab } from "./ImpactTab";
import { MetricsTab } from "./MetricsTab";
import { ReviewTab } from "./ReviewTab";
import { Selectors } from "./Selectors";
import styles from "./ChangeScreen.module.css";

const TAB_IDS = TABS.map((tab) => tab.id);

/** The tab list: the arrow keys select the next or the previous view. */
function Tabs() {
  return (
    <div
      class={styles.tabs}
      role={ROLE.tablist}
      aria-label={t(I18N_KEYS.CHANGE_VIEW_TABS_LABEL)}
      onKeyDown={(event) =>
        moveAlongTabs(event, TAB_IDS, changeTab(), showChangeTab, TAB_ID_PREFIX)
      }
    >
      <For each={TABS}>
        {(tab) => (
          <BareButton
            role={ROLE.tab}
            id={`${TAB_ID_PREFIX}${tab.id}`}
            class={cx(styles.tab, changeTab() === tab.id && styles.on)}
            aria-selected={changeTab() === tab.id}
            aria-controls={PANEL_ID}
            tabindex={changeTab() === tab.id ? TAB_STOP.on : TAB_STOP.off}
            onClick={() => showChangeTab(tab.id)}
          >
            {t(tab.label)}
          </BareButton>
        )}
      </For>
    </div>
  );
}

/** The failure of the read, with its code; the text of `CMP-301` says to scan fully on the tab Scan. */
function Failure() {
  return (
    <Show when={changeFailure()}>
      {(failure) => (
        <NoticeBox
          alert
          class={styles.alert}
          text={
            failure().code === null
              ? codelessText(failure(), I18N_KEYS.CHANGE_VIEW_LOAD_FAILED)
              : errorText(failure().code as ErrorCode)
          }
          code={failure().code}
        />
      )}
    </Show>
  );
}

/** The calm hint that the newest snapshot has no base it can be compared with. */
function NoBase() {
  return (
    <Show when={changeNoBase()}>
      <NoticeBox text={t(I18N_KEYS.CHANGE_VIEW_NO_BASE)} />
    </Show>
  );
}

/** The panel of the view that is shown. */
function Views(props: { project: number }) {
  return (
    <div
      role={ROLE.tabpanel}
      id={PANEL_ID}
      class={styles.panel}
      aria-labelledby={`${TAB_ID_PREFIX}${changeTab()}`}
    >
      <Switch>
        <Match when={changeTab() === TAB.impact}>
          <Show when={changeAnswer()}>{(answer) => <ImpactTab answer={answer()} />}</Show>
        </Match>
        <Match when={changeTab() === TAB.compare}>
          <CompareTab answer={changeAnswer()} />
        </Match>
        <Match when={changeTab() === TAB.metrics}>
          <MetricsTab project={props.project} answer={changeAnswer()} />
        </Match>
        <Match when={changeTab() === TAB.review}>
          <ReviewTab project={props.project} />
        </Match>
      </Switch>
    </div>
  );
}

/** What the screen shows for a project: a note while the scans are read or if there are too few,
 * otherwise the views. */
function Content(props: { project: number }) {
  const tooFew = () => (changeScans()?.snapshots.length ?? MIN_SCANS) < MIN_SCANS;
  return (
    <>
      <Failure />
      <NoBase />
      <Show when={changeReading() && changeScans() === null}>
        <p class={styles.status} role="status">
          {t(I18N_KEYS.CHANGE_VIEW_READING)}
        </p>
      </Show>
      <Show
        when={!tooFew()}
        fallback={<p class={styles.status}>{t(I18N_KEYS.CHANGE_VIEW_TOO_FEW)}</p>}
      >
        <Show when={changeScans() !== null}>
          <Selectors project={props.project} />
          <Tabs />
          <Views project={props.project} />
        </Show>
      </Show>
    </>
  );
}

/** The button of the view "Metrics": always there, greyed out with the reason while there is no
 * answer. It copies the level and the metric that are chosen, so that the text is what the lists
 * show. */
function MetricsCopy(props: { project: number }) {
  const unavailable = () =>
    changeMetrics() !== null
      ? undefined
      : t(
          changeMetricsFailure() === null
            ? I18N_KEYS.CHANGE_METRICS_COPY_WAITING
            : I18N_KEYS.CHANGE_METRICS_COPY_FAILED,
        );
  return (
    <CopyMarkdown
      command={COMMAND.metricsMarkdown}
      unavailable={unavailable()}
      input={() => ({
        project: props.project,
        base: changeMetrics()?.base.snapshot,
        target: changeMetrics()?.target.snapshot,
        level: changeMetrics()?.level,
        ...(changeMetricsMetric() === METRIC_ALL ? {} : { metrics: [changeMetricsMetric()] }),
      })}
    />
  );
}

/** The button "Copy as Markdown" of the view that is shown: the impact or the metrics. */
function CopyButtons() {
  return (
    <>
      <Show when={changeTab() === TAB.impact ? changeAnswer() : null}>
        {(answer) => (
          <Show when={activeProject()}>
            {(project) => (
              <CopyMarkdown
                command={COMMAND.markdown}
                input={() => ({
                  project: project(),
                  base: answer().base.snapshot,
                  target: answer().target.snapshot,
                })}
              />
            )}
          </Show>
        )}
      </Show>
      <Show when={changeTab() === TAB.metrics}>
        <Show when={activeProject()}>{(project) => <MetricsCopy project={project()} />}</Show>
      </Show>
    </>
  );
}

/** Reads the comparison again a moment after the filter changed, so typing in the search does not
 * ask the server for every letter. */
function filterReads(): void {
  let timer: ReturnType<typeof setTimeout> | undefined;
  createEffect(
    on(
      changeFilter,
      () => {
        clearTimeout(timer);
        const project = activeProject();
        if (project !== null) {
          timer = setTimeout(() => reloadForFilter(project), FILTER_DELAY_MS);
        }
      },
      { defer: true },
    ),
  );
  onCleanup(() => clearTimeout(timer));
}

/** Reads the comparison again when the sort of the shown view or the view itself changes: the server
 * sorts before it cuts the lists, so another sort can bring other symbols into the lists
 * (ADR 0205). */
function sortReads(): void {
  createEffect(
    on(
      () => [changeTab(), impactOrder(), compareOrder()],
      () => {
        const project = activeProject();
        if (project !== null) {
          reloadForFilter(project);
        }
      },
      { defer: true },
    ),
  );
  createEffect(
    on(
      () => [METRICS_ORDER.worse[0](), METRICS_ORDER.better[0]()],
      () => {
        const project = activeProject();
        if (project !== null) {
          reloadMetricsForSort(project);
        }
      },
      { defer: true },
    ),
  );
}

/** Keeps the question (tab, filter, sort, scans) in the address, so that going back finds it
 * (ADR 0157). */
function keepAddress(): void {
  createEffect(() =>
    writeChangeAddress({
      project: activeProject(),
      tab: changeTab(),
      filter: changeFilter(),
      picked: changePicked(),
      impactSort: impactOrder(),
      compareSort: compareOrder(),
    }),
  );
}

/** The row and the scrolls the entry of the history holds, if they were written for this project
 * and the newest snapshot: after a scan the rows they name may be gone. */
function storedView(stored: ViewMemory<ChangeView> | null): ChangeView | null {
  const project = activeProject();
  const generation = newestSnapshot();
  return project === null || generation === null
    ? null
    : viewIfCurrent(stored, project, generation);
}

/** Keeps the view (selected row, scroll) in the entry of the history, and puts it back once the
 * answer is read, if no scan has written a newer snapshot since (ADR 0157). */
function keepView(root: () => HTMLElement | undefined): void {
  const stored = peekView<ChangeView>(VIEW_NAME);
  let ready = false;
  let stop = () => {};
  const save = () => {
    const project = activeProject();
    const generation = newestSnapshot();
    const box = root();
    if (ready && project !== null && generation !== null && box !== undefined) {
      const data = { row: changeRowKey(), scrolls: readScrolls(box) };
      writeView<ChangeView>(VIEW_NAME, { project, generation, data });
    }
  };
  createEffect(() => {
    changeRowKey();
    save();
  });
  createEffect(() => {
    const settled = !changeReading() && (changeScans() !== null || changeFailure() !== null);
    if (ready || !settled || activeProject() === null) {
      return;
    }
    const view = storedView(stored);
    const answer = changeAnswer();
    const rows = answer === null ? [] : impactRows(answer);
    if (view?.row && rows.some((row) => row.key === view.row)) {
      selectChangeRow(view.row);
    }
    const box = root();
    stop = view !== null && box !== undefined ? restoreScrolls(box, view.scrolls) : stop;
    ready = true;
    save();
  });
  onCleanup(onBeforeNavigate(save));
  onCleanup(() => stop());
  saveWhenScrollIdle(save, root);
}

/** The screen "Change": what the difference between two scans of the project hits (ADR 0097,
 * mocks 29 and erw-auswirkung). One call, `scans.impact`, serves both views. */
export function ChangeScreen() {
  const restored = readChangeAddress();
  let screen: HTMLElement | undefined;
  createEffect(
    on(activeProject, (id, before) => {
      // The pair in the address belongs to the project it was written for.
      const mine = before === undefined && (restored.project === null || restored.project === id);
      const wanted = enterChange(mine ? restored : null);
      if (id !== null) {
        void loadChange(id, wanted);
      }
    }),
  );
  useLiveRefresh(activeProject, refreshChange);
  onCleanup(() => {
    resetChange();
    clearJump();
  });
  filterReads();
  sortReads();
  keepAddress();
  keepView(() => screen);
  return (
    <section class={styles.screen} ref={screen}>
      <header class={styles.head}>
        <h1>{t(I18N_KEYS.CHANGE_VIEW_TITLE)}</h1>
        <span class={styles.sub}>{t(I18N_KEYS.CHANGE_VIEW_SUBTITLE)}</span>
        <span class={styles.spacer} />
        <CopyButtons />
      </header>
      <JumpMissing noteClass={styles.status} alertClass={styles.alert} />
      <Show
        when={activeProject()}
        fallback={<p class={styles.status}>{t(I18N_KEYS.CHANGE_VIEW_NO_PROJECT)}</p>}
      >
        {(project) => <Content project={project()} />}
      </Show>
    </section>
  );
}
