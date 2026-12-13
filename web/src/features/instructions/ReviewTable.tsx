import { createSignal, For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { sortedBy, type SortState } from "../../shared/table/sort";
import { TONE } from "../../shared/ui/consts";
import { Pill } from "../../shared/ui/Pill";
import {
  HINT_LABELS,
  REVIEW_COLUMN,
  REVIEW_COLUMNS,
  REVIEW_HEADS,
  REVIEW_SORT,
  REVIEW_TABLE_KEY,
  SIGN,
} from "./consts";
import { changeOf, hintKinds } from "./hints";
import { whenLong } from "./format";
import { AuthorMark } from "./Marks";
import { chooseOnKey } from "./rowKeys";
import { ListTable } from "./ListTable";
import { ScopeLink } from "./Scope";
import type { Review } from "./types";
import styles from "./Instructions.module.css";
import { bindSortToAddress } from "../../shared/table/addressSort";

const columns = createTableColumns(REVIEW_TABLE_KEY, REVIEW_COLUMNS);
const [sort, setSort] = createSignal<SortState | null>(REVIEW_SORT);

/** Forgets the sort (the tests of the screen). */
export function resetReviewSort(): void {
  setSort(REVIEW_SORT);
}

/** The size of a change: the lines it adds plus the lines it drops. */
export function sizeOfChange(review: Review): number {
  const change = changeOf(review.text, review.approved);
  return change.added + change.removed;
}

/** The value of a proposal in a column. */
function valueOf(review: Review, column: string): string | number | null {
  switch (column) {
    case REVIEW_COLUMN.title:
      return review.title;
    case REVIEW_COLUMN.author:
      return review.author;
    case REVIEW_COLUMN.scope:
      return `${review.instruction.scope.kind} ${review.instruction.scope.name}`;
    case REVIEW_COLUMN.received:
      return review.created;
    case REVIEW_COLUMN.change:
      return sizeOfChange(review);
    default:
      return hintKinds(review.text).length;
  }
}

/** The size of the change as "+14 -0": the lines the proposal adds and the lines it drops. */
function Change(props: { review: Review }) {
  const change = () => changeOf(props.review.text, props.review.approved);
  return (
    <span class={styles.mono}>
      {SIGN.added}
      {change().added} {SIGN.removed}
      {change().removed}
    </span>
  );
}

/** The marks of a proposal and the note that it is outdated. */
function Marks(props: { review: Review }) {
  return (
    <span class={styles.pills}>
      <Show when={props.review.outdated}>
        <Pill tone={TONE.bad} compact title={t(I18N_KEYS.INSTR_REVIEW_OUTDATED_HINT)}>
          {t(I18N_KEYS.INSTR_REVIEW_OUTDATED)}
        </Pill>
      </Show>
      <For each={hintKinds(props.review.text)}>
        {(kind) => (
          <Pill tone={TONE.warn} compact>
            {t(HINT_LABELS[kind])}
          </Pill>
        )}
      </For>
    </span>
  );
}

/** One row of the table of proposals. */
function Row(props: { review: Review; chosen: boolean; onChoose: (key: string) => void }) {
  const choose = () => props.onChoose(props.review.key);
  return (
    <tr
      class={props.chosen ? styles.selected : undefined}
      tabindex={0}
      aria-selected={props.chosen}
      onClick={choose}
      onKeyDown={(event) => chooseOnKey(event, choose)}
    >
      <td title={props.review.title}>{props.review.title}</td>
      <td>
        <AuthorMark name={props.review.author} agent />
      </td>
      <td>
        <ScopeLink scope={props.review.instruction.scope} />
      </td>
      <td>{whenLong(props.review.created, currentLanguage())}</td>
      <td>
        <Change review={props.review} />
      </td>
      <td>
        <Marks review={props.review} />
      </td>
    </tr>
  );
}

/** The table of the proposals that wait: sortable, with a handle on every column, left aligned. */
export function ReviewTable(props: {
  rows: readonly Review[];
  chosen: string | null;
  onChoose: (key: string) => void;
}) {
  bindSortToAddress(REVIEW_TABLE_KEY, sort, setSort, REVIEW_SORT);
  return (
    <ListTable
      label={t(I18N_KEYS.INSTR_REVIEW_TABLE_LABEL)}
      columns={columns}
      heads={REVIEW_HEADS}
      sort={sort()}
      onSort={setSort}
    >
      <For each={sortedBy(props.rows, sort(), valueOf, currentLanguage())}>
        {(review) => (
          <Row review={review} chosen={props.chosen === review.key} onChoose={props.onChoose} />
        )}
      </For>
    </ListTable>
  );
}
