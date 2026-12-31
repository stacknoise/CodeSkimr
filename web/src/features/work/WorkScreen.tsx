import { createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { currentLanguage, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { SortedTable } from "../../shared/table/SortedTable";
import { Button, LinkButton } from "../../shared/ui/Button";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { Pill } from "../../shared/ui/Pill";
import { SearchField } from "../../shared/ui/SearchField";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import { navigate } from "../../app/router";
import { WORK_PAGE_ROUTE } from "../../app/consts";
import { ago } from "../projects/format";
import { chooseWork } from "./page";
import {
  COLUMNS,
  FILTER,
  KIND_TEXT,
  REFRESH_MS,
  PHASE_LOOK,
  SORT_KEY,
  TABLE_KEY,
  type Filter,
} from "./consts";
import {
  dropWork,
  loadWorks,
  resumeWorks,
  setFollow,
  workFailure,
  workList,
  workResumeAsked,
  workResumeFailed,
} from "./store";
import { countsOf, isEnded, visibleWorks, type WorkList, type WorkRow } from "./works";
import styles from "./WorkScreen.module.css";

const columns = createTableColumns(
  TABLE_KEY,
  COLUMNS.map((column) => column.id),
  true,
);

/** The value a work has in a column, for the sort. */
function valueOf(row: WorkRow, column: string): string | number {
  const values: Record<string, string | number> = {
    name: row.name,
    kind: row.kind,
    phase: row.phase,
    updated: row.updated,
  };
  return values[column] ?? "";
}

/** Opens the page of a work. */
function openPage(work: number): void {
  chooseWork(work);
  navigate(WORK_PAGE_ROUTE.path);
}

/** One row: the branch or folder, its source, its phase and when it changed last. */
function WorkLine(props: { row: WorkRow }) {
  const look = () => PHASE_LOOK[props.row.phase];
  return (
    <tr>
      <td class={styles.branch} title={props.row.name}>
        <LinkButton onClick={() => openPage(props.row.id)}>{props.row.name}</LinkButton>
      </td>
      <td>{t(KIND_TEXT[props.row.kind] ?? I18N_KEYS.WORK_SOURCE_BRANCH)}</td>
      <td>
        <Show when={look()} fallback={props.row.phase}>
          {(phase) => <Pill tone={phase().tone as never}>{t(phase().text)}</Pill>}
        </Show>
      </td>
      <td>{ago(props.row.updated, Date.now(), currentLanguage())}</td>
      <td>
        <Show when={!isEnded(props.row)}>
          <Button title={t(I18N_KEYS.WORK_DROP_HINT)} onClick={() => void dropWork(props.row.id)}>
            {t(I18N_KEYS.WORK_DROP)}
          </Button>
        </Show>
      </td>
    </tr>
  );
}

/** The box that tells that the poller stopped after a refused login, with the button that lets it go on. */
function StoppedNotice() {
  return (
    <div class={styles.notice} role="status">
      <h2>{t(I18N_KEYS.WORK_STOPPED_TITLE)}</h2>
      <p>{t(I18N_KEYS.WORK_STOPPED_NOTE)}</p>
      <Button onClick={() => void resumeWorks()}>{t(I18N_KEYS.WORK_RESUME)}</Button>
      <Show when={workResumeAsked()}>
        <p>{t(I18N_KEYS.WORK_RESUME_ASKED)}</p>
      </Show>
      <Show when={workResumeFailed()}>
        <p>{t(I18N_KEYS.WORK_RESUME_FAILED)}</p>
      </Show>
    </div>
  );
}

/** The box of a project that does not follow its branches yet (ADR 0316), with the switch. */
function FollowNotice() {
  return (
    <div class={styles.notice} role="status">
      <h2>{t(I18N_KEYS.WORK_FOLLOW_TITLE)}</h2>
      <p>{t(I18N_KEYS.WORK_FOLLOW_NOTE)}</p>
      <Button onClick={() => void setFollow(true)}>{t(I18N_KEYS.WORK_FOLLOW_ON)}</Button>
    </div>
  );
}

/** The tabs above the list, each with the number of works it holds. */
function Tabs(props: { rows: readonly WorkRow[]; value: Filter; onChange: (id: Filter) => void }) {
  const counts = createMemo(() => countsOf(props.rows));
  const tab = (id: Filter, key: MessageKey) => ({ id, text: t(key, { count: counts()[id] }) });
  return (
    <div class={styles.tabs}>
      <ToggleGroup
        label={t(I18N_KEYS.WORK_FILTER_LABEL)}
        options={[
          tab(FILTER.all, I18N_KEYS.WORK_FILTER_ALL),
          tab(FILTER.running, I18N_KEYS.WORK_FILTER_RUNNING),
          tab(FILTER.ended, I18N_KEYS.WORK_FILTER_ENDED),
        ]}
        value={props.value}
        onChange={props.onChange}
      />
    </div>
  );
}

/** The tabs, the search and the table of the works of the open project. */
function Works(props: { rows: readonly WorkRow[] }) {
  const [filter, setFilter] = createSignal<Filter>(FILTER.all);
  const [text, setText] = createSignal("");
  const shown = createMemo(() => visibleWorks(props.rows, filter(), text()));
  const sorting = createSorting(shown, valueOf, SORT_KEY);
  return (
    <>
      <Tabs rows={props.rows} value={filter()} onChange={setFilter} />
      <SearchField value={text()} label={t(I18N_KEYS.WORK_SEARCH)} onInput={setText} />
      <Show
        when={props.rows.length > 0}
        fallback={<p class={styles.empty}>{t(I18N_KEYS.WORK_EMPTY)}</p>}
      >
        <div class={styles.card}>
          <SortedTable
            class={styles.table}
            columns={columns}
            heads={COLUMNS}
            sort={sorting.sort()}
            onSort={sorting.setSort}
          >
            <For each={sorting.sorted()}>{(row) => <WorkLine row={row} />}</For>
          </SortedTable>
          <Show when={shown().length === 0}>
            <p class={styles.empty}>{t(I18N_KEYS.WORK_NO_MATCH)}</p>
          </Show>
        </div>
      </Show>
    </>
  );
}

/** What an area that is on shows: the notices of the project and its works. */
function Area(props: { answer: WorkList }) {
  return (
    <>
      <Show when={props.answer.stopped}>
        <StoppedNotice />
      </Show>
      <Show
        when={props.answer.follow}
        fallback={
          <>
            <FollowNotice />
            <Show when={props.answer.works.length > 0}>
              <Works rows={props.answer.works} />
            </Show>
          </>
        }
      >
        <Works rows={props.answer.works} />
        <Button title={t(I18N_KEYS.WORK_FOLLOW_OFF_HINT)} onClick={() => void setFollow(false)}>
          {t(I18N_KEYS.WORK_FOLLOW_OFF)}
        </Button>
      </Show>
    </>
  );
}

/** The area "Work in progress" (ADR 0315, mock 171): the branches an agent works on. */
export function WorkScreen() {
  onMount(() => {
    void loadWorks();
    const timer = setInterval(() => void loadWorks(), REFRESH_MS);
    onCleanup(() => clearInterval(timer));
  });
  return (
    <>
      <header>
        <h1>{t(I18N_KEYS.WORK_TITLE)}</h1>
        <p class={styles.sub}>{t(I18N_KEYS.WORK_SUBTITLE)}</p>
      </header>
      <LoadFailure failure={workFailure()} fallback={I18N_KEYS.WORK_LOAD_FAILED} />
      <Show
        when={activeProject() !== null}
        fallback={<p class={styles.empty}>{t(I18N_KEYS.WORK_NO_PROJECT)}</p>}
      >
        <Show when={workList()}>
          {(answer) => (
            <Show
              when={answer().enabled}
              fallback={
                <div class={styles.notice}>
                  <h2>{t(I18N_KEYS.WORK_OFF_TITLE)}</h2>
                  <p>{t(I18N_KEYS.WORK_OFF_NOTE)}</p>
                </div>
              }
            >
              <Area answer={answer()} />
            </Show>
          )}
        </Show>
      </Show>
    </>
  );
}
