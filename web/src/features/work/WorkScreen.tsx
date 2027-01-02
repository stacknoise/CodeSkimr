import { createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { currentLanguage, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { createTableColumns } from "../../shared/table/columns";
import { createSorting } from "../../shared/table/createSorting";
import { SortedTable } from "../../shared/table/SortedTable";
import { Button, LinkButton } from "../../shared/ui/Button";
import { DropDialog } from "./DropDialog";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { Pill } from "../../shared/ui/Pill";
import { SearchField } from "../../shared/ui/SearchField";
import { ChoiceSelect } from "../../shared/ui/ChoiceSelect";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import { navigate } from "../../app/router";
import { WORK_PAGE_ROUTE } from "../../app/consts";
import { ago } from "../projects/format";
import { chooseWork } from "./page";
import {
  COLUMNS,
  FILTER,
  KIND_TEXT,
  NO_NOTABLE_RANK,
  NO_REVIEW_RANK,
  REFRESH_MS,
  PHASE_LOOK,
  SOURCE_ALL,
  SORT_KEY,
  TABLE_KEY,
  type Filter,
} from "./consts";
import {
  askDrop,
  dropWork,
  workToDrop,
  loadWorks,
  resumeWorks,
  setFollow,
  workFailure,
  workList,
  workResumeAsked,
  workResumeFailed,
} from "./store";
import { countsOf, isEnded, sourcesOf, visibleWorks, type WorkList, type WorkRow } from "./works";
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
    review: row.review === null ? NO_REVIEW_RANK : row.review.total - row.review.checked,
    notable:
      row.notable === null
        ? NO_NOTABLE_RANK
        : row.notable.high + row.notable.layer_breaks + row.notable.changed_again,
  };
  return values[column] ?? "";
}

/** Opens the page of a work. */
function openPage(work: number): void {
  chooseWork(work);
  navigate(WORK_PAGE_ROUTE.path);
}

/** The words of a cell that counts something: which texts it takes and the counts, `null` while
 * nothing was counted; `empty` tells that the counts are all zero. */
function countText(
  texts: { none: MessageKey; clear: MessageKey; fill: MessageKey },
  counts: { values: Record<string, number>; empty: boolean } | null,
): string {
  if (counts === null) {
    return t(texts.none);
  }
  return counts.empty ? t(texts.clear) : t(texts.fill, counts.values);
}

/** How far the review of a work is, in words. */
function reviewText(row: WorkRow): string {
  const review = row.review;
  return countText(
    {
      none: I18N_KEYS.WORK_REVIEW_NONE,
      clear: I18N_KEYS.WORK_REVIEW_NOTHING,
      fill: I18N_KEYS.WORK_REVIEW_PROGRESS,
    },
    review === null
      ? null
      : { values: { checked: review.checked, total: review.total }, empty: review.total === 0 },
  );
}

/** What stands out in a work, in words. */
function notableText(row: WorkRow): string {
  const notable = row.notable;
  return countText(
    {
      none: I18N_KEYS.WORK_NOTABLE_NONE,
      clear: I18N_KEYS.WORK_NOTABLE_CLEAR,
      fill: I18N_KEYS.WORK_NOTABLE_COUNTS,
    },
    notable === null
      ? null
      : {
          values: {
            high: notable.high,
            breaks: notable.layer_breaks,
            again: notable.changed_again,
          },
          empty: notable.high + notable.layer_breaks + notable.changed_again === 0,
        },
  );
}

/** One row: the branch or folder, its source, its phase, when it changed last, how far its
 * review is and what stands out in it. */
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
      <td>{reviewText(props.row)}</td>
      <td>{notableText(props.row)}</td>
      <td>
        <Show when={!isEnded(props.row)}>
          <Button
            title={t(I18N_KEYS.WORK_DROP_HINT)}
            onClick={() => askDrop({ id: props.row.id, name: props.row.name })}
          >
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
          tab(FILTER.waiting, I18N_KEYS.WORK_FILTER_WAITING),
          tab(FILTER.running, I18N_KEYS.WORK_FILTER_RUNNING),
          tab(FILTER.ended, I18N_KEYS.WORK_FILTER_ENDED),
        ]}
        value={props.value}
        onChange={props.onChange}
      />
    </div>
  );
}

/** The dropdown that narrows the list to one kind of source. */
function SourceFilter(props: {
  rows: readonly WorkRow[];
  value: string;
  onChange: (id: string) => void;
}) {
  const options = () => [
    { id: SOURCE_ALL, text: t(I18N_KEYS.WORK_SOURCE_ALL) },
    ...sourcesOf(props.rows).map((kind) => ({
      id: kind,
      text: t(KIND_TEXT[kind] ?? I18N_KEYS.WORK_SOURCE_BRANCH),
    })),
  ];
  return (
    <ChoiceSelect
      ordered
      label={t(I18N_KEYS.WORK_SOURCE_LABEL)}
      options={options()}
      value={props.value}
      onChange={props.onChange}
    />
  );
}

/** What the source of a work is and how CodeSkimr reads it, as the mock of the area shows it. */
function InfoCard() {
  return (
    <div class={styles.info}>
      <h2>{t(I18N_KEYS.WORK_INFO_CLOUD_TITLE)}</h2>
      <p>{t(I18N_KEYS.WORK_INFO_CLOUD_NOTE)}</p>
    </div>
  );
}

/** The tabs, the search and the table of the works of the open project. */
function Works(props: { rows: readonly WorkRow[] }) {
  const [filter, setFilter] = createSignal<Filter>(FILTER.all);
  const [text, setText] = createSignal("");
  const [source, setSource] = createSignal(SOURCE_ALL);
  const shown = createMemo(() => visibleWorks(props.rows, filter(), text(), source()));
  const sorting = createSorting(shown, valueOf, SORT_KEY);
  return (
    <>
      <Tabs rows={props.rows} value={filter()} onChange={setFilter} />
      <SearchField value={text()} label={t(I18N_KEYS.WORK_SEARCH)} onInput={setText} />
      <SourceFilter rows={props.rows} value={source()} onChange={setSource} />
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
      <InfoCard />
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
/** The question before a work is dropped, while one is asked. */
function DropAsk() {
  return (
    <Show when={workToDrop()}>
      {(work) => (
        <DropDialog
          name={work().name}
          onNo={() => askDrop(null)}
          onYes={() => {
            const id = work().id;
            askDrop(null);
            void dropWork(id);
          }}
        />
      )}
    </Show>
  );
}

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
      <DropAsk />
    </>
  );
}
