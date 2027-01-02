import { createEffect, For, Match, on, onCleanup, onMount, Show, Switch } from "solid-js";
import { navigate } from "../../app/router";
import { WORK_ROUTE } from "../../app/consts";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { SortedTable } from "../../shared/table/SortedTable";
import { Button } from "../../shared/ui/Button";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { Pill } from "../../shared/ui/Pill";
import { TabBar } from "../../shared/ui/TabBar";
import { Figure } from "../change/Figure";
import parts from "../change/Parts.module.css";
import type { ChangeAnswer } from "../change/types";
import {
  CAUSE_TEXT,
  CHANGES,
  CHANGES_COLUMNS,
  CHANGES_TABLE_KEY,
  SORT_KEY,
  PAGE_REFRESH_MS,
  PHASE_LOOK,
  SINCE_NOTE,
  TAB,
  TAB_ID_PREFIX,
} from "./consts";
import { changeRows, isCut, layerBreaks, type ChangeRow } from "./changes";
import { activeProject } from "../../shared/project/active";
import { loadChanges, openWork, pageTab, resetWorkPage, showPageTab, workChanges } from "./page";
import { loadTask, resetTask } from "./task";
import { HistoryTab } from "./HistoryTab";
import { loadHistory, resetHistory } from "./history";
import { loadPlan, resetPlan } from "./plan";
import { loadReview, resetReview } from "./review";
import { PlanTab } from "./PlanTab";
import { ReviewTab } from "./ReviewTab";
import { TaskTab } from "./TaskTab";
import { BaseBar } from "./BaseBar";
import { loadWorks, workList } from "./store";
import styles from "./WorkScreen.module.css";

const columns = createTableColumns(
  CHANGES_TABLE_KEY,
  CHANGES_COLUMNS.map((column) => column.id),
  true,
);

/** The figures at the head: new, changed and removed symbols and the new layer breaks. */
function Figures(props: { answer: ChangeAnswer }) {
  return (
    <div class={parts.figures}>
      <Figure
        label={t(I18N_KEYS.CHANGE_VIEW_CARD_ADDED)}
        value={String(props.answer.added.total)}
      />
      <Figure
        label={t(I18N_KEYS.CHANGE_VIEW_CARD_CHANGED)}
        value={String(props.answer.changed.total)}
      />
      <Figure
        label={t(I18N_KEYS.CHANGE_VIEW_CARD_REMOVED)}
        value={String(props.answer.removed.total)}
      />
      <Figure
        label={t(I18N_KEYS.WORK_PAGE_LAYER_BREAKS)}
        value={String(layerBreaks(props.answer))}
      />
    </div>
  );
}

/** The sorted table of the changed symbols. */
function SymbolTable(props: { rows: ChangeRow[] }) {
  const sorting = createSorting(
    () => props.rows,
    (row, column) => row[column as keyof ChangeRow] ?? "",
    SORT_KEY,
  );
  return (
    <div class={styles.card}>
      <SortedTable
        class={styles.table}
        columns={columns}
        heads={CHANGES_COLUMNS}
        sort={sorting.sort()}
        onSort={sorting.setSort}
      >
        <For each={sorting.sorted()}>
          {(row) => (
            <tr>
              <td>
                <Pill>{t(CAUSE_TEXT[row.cause])}</Pill>
              </td>
              <td class={styles.branch} title={row.name}>
                {row.name}
              </td>
              <td>{row.kind}</td>
              <td class={styles.branch} title={row.path}>
                {row.path}
              </td>
            </tr>
          )}
        </For>
      </SortedTable>
    </div>
  );
}

/** The figures, then the symbols one by one. */
function Changes(props: { answer: ChangeAnswer }) {
  const rows = () => changeRows(props.answer);
  return (
    <>
      <Figures answer={props.answer} />
      <Show when={isCut(props.answer)}>
        <p class={styles.sub}>{t(I18N_KEYS.WORK_PAGE_CUT)}</p>
      </Show>
      <Show
        when={rows().length > 0}
        fallback={<p class={styles.empty}>{t(I18N_KEYS.WORK_PAGE_NO_CHANGES)}</p>}
      >
        <SymbolTable rows={rows()} />
      </Show>
    </>
  );
}

/** What the tab "Changes" shows while it reads, when there is nothing to compare yet, or on failure. */
function ChangesTab() {
  return (
    <>
      <BaseBar />
      <ChangesBody />
    </>
  );
}

/** The body of the tab "Changes" below the bar. */
function ChangesBody() {
  return (
    <Switch>
      <Match when={workChanges().status === CHANGES.note}>
        <p class={styles.empty} role="status">
          {t(SINCE_NOTE[workChanges().note ?? ""] ?? I18N_KEYS.WORK_PAGE_NO_CHANGES)}
        </p>
      </Match>
      <Match when={workChanges().status === CHANGES.none}>
        <div class={styles.notice} role="status">
          <h2>{t(I18N_KEYS.WORK_PAGE_NONE_TITLE)}</h2>
          <p>{t(I18N_KEYS.WORK_PAGE_NONE_NOTE)}</p>
        </div>
      </Match>
      <Match when={workChanges().status === CHANGES.failed}>
        <LoadFailure
          failure={{ code: workChanges().code }}
          fallback={I18N_KEYS.WORK_PAGE_LOAD_FAILED}
        />
      </Match>
      <Match when={workChanges().status === CHANGES.ready}>
        <Show when={workChanges().answer}>{(answer) => <Changes answer={answer()} />}</Show>
      </Match>
      <Match when={true}>
        <p class={styles.empty}>{t(I18N_KEYS.WORK_PAGE_LOADING)}</p>
      </Match>
    </Switch>
  );
}

/** Reads the works and what the shown tab holds: its task or its changes. */
function refreshShownTab(): void {
  void loadWorks();
  const loads = {
    [TAB.task]: loadTask,
    [TAB.changes]: loadChanges,
    [TAB.review]: loadReview,
    [TAB.history]: loadHistory,
    [TAB.plan]: loadPlan,
  };
  void loads[pageTab()]();
}

/** Keeps the shown tab fresh while the page is open and forgets the chosen work when the
 * project changes, since another project has other works. */
function keepPageFresh(): void {
  onMount(() => {
    refreshShownTab();
    const timer = setInterval(refreshShownTab, PAGE_REFRESH_MS);
    onCleanup(() => clearInterval(timer));
  });
  // The other tab is read when it is shown, so one round asks the server for one comparison only.
  createEffect(on(pageTab, refreshShownTab, { defer: true }));
  createEffect(
    on(
      activeProject,
      () => {
        resetWorkPage();
        resetTask();
        resetReview();
        resetHistory();
        resetPlan();
        navigate(WORK_ROUTE.path);
      },
      { defer: true },
    ),
  );
}

/** The strip of tabs and the tab that is shown. */
function Tabs() {
  return (
    <>
      <TabBar
        idPrefix={TAB_ID_PREFIX}
        label={t(I18N_KEYS.WORK_PAGE_TAB_LABEL)}
        current={pageTab()}
        onSelect={showPageTab}
        tabs={[
          { id: TAB.task, label: t(I18N_KEYS.WORK_PAGE_TAB_TASK) },
          { id: TAB.changes, label: t(I18N_KEYS.WORK_PAGE_TAB_CHANGES) },
          { id: TAB.review, label: t(I18N_KEYS.WORK_PAGE_TAB_REVIEW) },
          { id: TAB.history, label: t(I18N_KEYS.WORK_PAGE_TAB_HISTORY) },
          { id: TAB.plan, label: t(I18N_KEYS.WORK_PAGE_TAB_PLAN) },
        ]}
      />
      <Switch>
        <Match when={pageTab() === TAB.task}>
          <TaskTab />
        </Match>
        <Match when={pageTab() === TAB.review}>
          <ReviewTab />
        </Match>
        <Match when={pageTab() === TAB.history}>
          <HistoryTab />
        </Match>
        <Match when={pageTab() === TAB.plan}>
          <PlanTab />
        </Match>
        <Match when={true}>
          <ChangesTab />
        </Match>
      </Switch>
    </>
  );
}

/** The page of one work (ADR 0315, mock 172): the task of the work and what it changed against its
 * fork point. The tabs for the review and the history follow with the packages that fill them. */
export function WorkPage() {
  keepPageFresh();
  const row = () => workList()?.works.find((work) => work.id === openWork());
  return (
    <>
      <header>
        <Button onClick={() => navigate(WORK_ROUTE.path)}>{t(I18N_KEYS.WORK_PAGE_BACK)}</Button>
        <Show when={row()} fallback={<h1>{t(I18N_KEYS.WORK_TITLE)}</h1>}>
          {(work) => (
            <h1>
              <span class={styles.branch}>{work().name}</span>
              <Show when={PHASE_LOOK[work().phase]}>
                {(phase) => (
                  <span class={styles.phase}>
                    <Pill tone={phase().tone as never}>{t(phase().text)}</Pill>
                  </span>
                )}
              </Show>
            </h1>
          )}
        </Show>
        <p class={styles.sub}>{t(I18N_KEYS.WORK_PAGE_SUBTITLE)}</p>
        <Show when={row()?.fork_approximate}>
          <p class={styles.sub} role="note">
            {t(I18N_KEYS.WORK_PAGE_FORK_APPROXIMATE)}
          </p>
        </Show>
      </header>
      <Show
        when={openWork() !== null}
        fallback={<p class={styles.empty}>{t(I18N_KEYS.WORK_PAGE_NO_WORK)}</p>}
      >
        <Tabs />
      </Show>
    </>
  );
}
