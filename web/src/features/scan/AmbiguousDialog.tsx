import { createMemo, createResource, createSignal, For, Show } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { SortedTable } from "../../shared/table/SortedTable";
import { sortedWithTies, type SortState } from "../../shared/table/sort";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { ExplorerLink } from "../explorer/ExplorerLink";
import { failed } from "../explorer/failure";
import { PLACE_ORDER } from "./ambiguousOrder";
import {
  AMBIGUOUS_COLUMN,
  AMBIGUOUS_COLUMNS,
  AMBIGUOUS_DIALOG_TITLE_ID,
  AMBIGUOUS_TABLE_KEY,
  CANDIDATES_SEPARATOR,
  COMMAND_AMBIGUOUS_PLACES,
} from "./consts";
import { ScanDialog } from "./ScanDialog";
import type { AmbiguousAnswer, AmbiguousPlace, AmbiguousSymbol } from "./types";
import { Spinner } from "../../shared/ui/Spinner";
import styles from "./AmbiguousDialog.module.css";

const columns = createTableColumns(
  AMBIGUOUS_TABLE_KEY,
  AMBIGUOUS_COLUMNS.map((column) => column.id),
);

/** A symbol as a jump to the explorer; a name the snapshot does not hold stays plain text. */
function SymbolLink(props: { symbol: AmbiguousSymbol; project: number; onJump: () => void }) {
  return (
    <Show when={props.symbol.id > 0} fallback={props.symbol.qualified_name}>
      <ExplorerLink
        place={{ ...props.symbol, layer: null }}
        project={props.project}
        onJump={props.onJump}
      >
        {props.symbol.qualified_name}
      </ExplorerLink>
    </Show>
  );
}

function Row(props: { place: AmbiguousPlace; project: number; onClose: () => void }) {
  return (
    <tr>
      <td class={styles.code} title={props.place.path}>
        {props.place.path}
      </td>
      <td class={styles.code}>{props.place.line}</td>
      <td class={styles.code} title={props.place.from.qualified_name}>
        <SymbolLink symbol={props.place.from} project={props.project} onJump={props.onClose} />
      </td>
      <td class={styles.code}>
        <For each={props.place.candidates}>
          {(candidate, index) => (
            <>
              <Show when={index() > 0}>{CANDIDATES_SEPARATOR}</Show>
              <SymbolLink symbol={candidate} project={props.project} onJump={props.onClose} />
            </>
          )}
        </For>
      </td>
    </tr>
  );
}

/** The table of the places; it sorts by every column and has a handle for every width. */
function Table(props: { answer: AmbiguousAnswer; project: number; onClose: () => void }) {
  const [sort, setSort] = createSignal<SortState | null>(null);
  const sorted = createMemo(() =>
    sortedWithTies(props.answer.places, sort(), PLACE_ORDER, currentLanguage()),
  );
  return (
    <div class={styles.wrap}>
      <SortedTable
        class={styles.table}
        columns={columns}
        heads={AMBIGUOUS_COLUMNS}
        sort={sort()}
        onSort={setSort}
      >
        <For each={sorted()}>
          {(place) => <Row place={place} project={props.project} onClose={props.onClose} />}
        </For>
      </SortedTable>
    </div>
  );
}

/** The list that was read: the table with a note if it was cut, or the word that there is none. */
function Done(props: { answer: AmbiguousAnswer; project: number; onClose: () => void }) {
  return (
    <Show
      when={props.answer.places.length > 0}
      fallback={<p class={styles.note}>{t(I18N_KEYS.SCAN_AMBIGUOUS_EMPTY)}</p>}
    >
      <p class={styles.note}>
        {t(I18N_KEYS.SCAN_AMBIGUOUS_SPLIT, {
          code: props.answer.total - props.answer.examples,
          examples: props.answer.examples,
        })}
      </p>
      <Table answer={props.answer} project={props.project} onClose={props.onClose} />
      <Show when={props.answer.total > props.answer.places.length}>
        <p class={styles.note}>
          {t(I18N_KEYS.SCAN_AMBIGUOUS_CUT, {
            shown: props.answer.places.length,
            total: props.answer.total,
          })}
        </p>
      </Show>
    </Show>
  );
}

/** The failure of the read, with its code if it has one. */
function Failure(props: { error: unknown }) {
  const code = () => failed(props.error).code;
  return (
    <NoticeBox
      alert
      text={code() === null ? t(I18N_KEYS.SCAN_AMBIGUOUS_FAILED) : errorText(code() as ErrorCode)}
      code={code()}
    />
  );
}

/** What the list is at: the word that it is read, the failure with its code, or the list. */
function Body(props: { project: number; onClose: () => void }) {
  const [answer] = createResource(props.project, (project) =>
    runCommand<AmbiguousAnswer>(COMMAND_AMBIGUOUS_PLACES, { project }),
  );
  return (
    <>
      <Show when={answer.loading}>
        <p class={`${styles.note} ${styles.loading}`} role="status">
          <Spinner />
          {t(I18N_KEYS.SCAN_AMBIGUOUS_LOADING)}
        </p>
      </Show>
      <Show when={answer.error}>{(error) => <Failure error={error()} />}</Show>
      <Show when={answer.error || answer.loading ? undefined : answer.latest}>
        {(done) => <Done answer={done()} project={props.project} onClose={props.onClose} />}
      </Show>
    </>
  );
}

/** The dialog with the places of the newest snapshot that match several symbols (`RES-301`, issue
 * #1916). The server makes the list from the stored references when the dialog opens. */
export function AmbiguousDialog(props: { project: number; onClose: () => void }) {
  return (
    <ScanDialog
      titleId={AMBIGUOUS_DIALOG_TITLE_ID}
      title={t(I18N_KEYS.SCAN_AMBIGUOUS_TITLE)}
      closeLabel={t(I18N_KEYS.SCAN_AMBIGUOUS_CLOSE)}
      onClose={props.onClose}
      classes={styles}
    >
      <p class={styles.note}>{t(I18N_KEYS.SCAN_AMBIGUOUS_HINT)}</p>
      <Body project={props.project} onClose={props.onClose} />
    </ScanDialog>
  );
}
