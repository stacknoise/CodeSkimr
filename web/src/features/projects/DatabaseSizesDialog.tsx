import { createMemo, createResource, createSignal, For, type Resource, Show } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { useKeydown } from "../../shared/keys/keydown";
import { useLayer } from "../../shared/keys/layers";
import { createTableColumns } from "../../shared/table/columns";
import { SortedHead } from "../../shared/table/SortedHead";
import type { SortState } from "../../shared/table/sort";
import { COPY } from "../../shared/ui/consts";
import { createCopier } from "../../shared/ui/copier";
import { useDialogFocus } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { failed } from "../explorer/failure";
import { CANCEL_KEY, PERCENT_SIGN } from "../scan/consts";
import {
  COMMAND_DATABASE_SIZES,
  DB_KIND,
  DB_SIZES_COLUMNS,
  DB_SIZES_COPY_LINE_BREAK,
  DB_SIZES_COPY_SEPARATOR,
  DB_SIZES_DIALOG_TITLE_ID,
  DB_SIZES_TABLE_KEY,
  PERCENT,
  SHARE_OPTIONS,
} from "./consts";
import { type Compact, createCompact } from "./compact";
import { CompactButton, CompactStatus } from "./CompactControls";
import { count, size } from "./format";
import { aboutText } from "./sizesAbout";
import { sortSpaces } from "./sizesOrder";
import type { DatabaseSizesAnswer, DatabaseSpace, ProjectRow } from "./types";
import styles from "./DatabaseSizesDialog.module.css";

const columns = createTableColumns(
  DB_SIZES_TABLE_KEY,
  DB_SIZES_COLUMNS.map((column) => column.id),
);

/** What a table or index is, in words. */
function kindText(kind: string): string {
  return kind === DB_KIND.index
    ? t(I18N_KEYS.PROJECTS_DB_SIZES_KIND_INDEX)
    : t(I18N_KEYS.PROJECTS_DB_SIZES_KIND_TABLE);
}

/** The share of a table or index in all that is used, as a text such as "23 %". */
function shareText(bytes: number, used: number): string {
  return new Intl.NumberFormat(currentLanguage(), SHARE_OPTIONS).format(
    used === 0 ? 0 : bytes / used,
  );
}

/** The width of the bar of a share as CSS: a number with a point, whatever the language is. */
function shareWidth(bytes: number, used: number): string {
  return (used === 0 ? 0 : (bytes / used) * PERCENT) + PERCENT_SIGN;
}

/** The table as plain text, one line per table or index, for a mail or a ticket. */
function asText(answer: DatabaseSizesAnswer): string {
  return answer.entries
    .map((space) =>
      [
        space.name,
        kindText(space.kind),
        size(space.bytes, currentLanguage()),
        shareText(space.bytes, answer.used_bytes),
        size(space.unused_bytes, currentLanguage()),
        count(space.cells, currentLanguage()),
      ].join(DB_SIZES_COPY_SEPARATOR),
    )
    .join(DB_SIZES_COPY_LINE_BREAK);
}

function Row(props: { space: DatabaseSpace; used: number }) {
  const language = () => currentLanguage();
  return (
    <tr>
      <td class={styles.name} title={aboutText(props.space) ?? props.space.name}>
        {props.space.name}
      </td>
      <td>{kindText(props.space.kind)}</td>
      <td class={styles.number}>{size(props.space.bytes, language())}</td>
      <td class={styles.number}>
        <span class={styles.share}>
          <span class={styles.bar} aria-hidden="true">
            <span
              class={styles.fill}
              style={{ width: shareWidth(props.space.bytes, props.used) }}
            />
          </span>
          {shareText(props.space.bytes, props.used)}
        </span>
      </td>
      <td class={styles.number}>{size(props.space.unused_bytes, language())}</td>
      <td class={styles.number}>{count(props.space.cells, language())}</td>
    </tr>
  );
}

/** The table of the tables and indexes; it sorts by every column and has a handle for every width. */
function Table(props: { answer: DatabaseSizesAnswer }) {
  const [sort, setSort] = createSignal<SortState | null>(null);
  const sorted = createMemo(() => sortSpaces(props.answer.entries, currentLanguage(), sort()));
  return (
    <div class={styles.wrap}>
      <table class={styles.table} style={columns.style()}>
        <SortedHead
          columns={columns}
          heads={DB_SIZES_COLUMNS}
          order={{ sort, setSort }}
          numberClass={styles.number}
        />
        <tbody>
          <For each={sorted()}>
            {(space) => <Row space={space} used={props.answer.used_bytes} />}
          </For>
        </tbody>
      </table>
    </div>
  );
}

/** One figure of the head: what it is and its size. */
function Figure(props: { label: string; bytes: number }) {
  return (
    <div class={styles.figure}>
      <span class={styles.label}>{props.label}</span>
      <b>{size(props.bytes, currentLanguage())}</b>
    </div>
  );
}

/** What the measurement is at: the bar while it runs, the failure with its code, the table or the
 * word that the file holds none. */
function Body(props: { answer: Resource<DatabaseSizesAnswer> }) {
  const done = () => (props.answer.error || props.answer.loading ? undefined : props.answer.latest);
  return (
    <>
      <Show when={props.answer.loading}>
        <div class={styles.busy} role="status">
          <span class={styles.indeterminate} aria-hidden="true" />
          {t(I18N_KEYS.PROJECTS_DB_SIZES_MEASURING)}
        </div>
        <p class={styles.note}>{t(I18N_KEYS.PROJECTS_DB_SIZES_NOTE)}</p>
      </Show>
      <Show when={props.answer.error}>
        {(error) => (
          <NoticeBox
            alert
            text={
              failed(error()).code === null
                ? t(I18N_KEYS.PROJECTS_DB_SIZES_FAILED)
                : errorText(failed(error()).code as ErrorCode)
            }
            code={failed(error()).code}
          />
        )}
      </Show>
      <Show when={done()}>
        {(table) => (
          <Show
            when={table().entries.length > 0}
            fallback={<p class={styles.note}>{t(I18N_KEYS.PROJECTS_DB_SIZES_EMPTY)}</p>}
          >
            <Table answer={table()} />
          </Show>
        )}
      </Show>
    </>
  );
}

/** The foot: the note on the cells and the buttons to measure again and to copy the table. */
function Foot(props: {
  answer: Resource<DatabaseSizesAnswer>;
  running: boolean;
  onAgain: () => void;
  compact: Compact;
}) {
  const copier = createCopier();
  const ready = () =>
    props.answer.error || props.answer.loading ? undefined : props.answer.latest;
  return (
    <div class={styles.foot}>
      <span class={styles.hint}>{t(I18N_KEYS.PROJECTS_DB_SIZES_CELLS_HINT)}</span>
      <button
        type="button"
        class={styles.button}
        disabled={props.answer.loading || props.running}
        title={props.running ? t(I18N_KEYS.PROJECTS_DB_SIZES_RUNNING) : undefined}
        onClick={props.onAgain}
      >
        {t(I18N_KEYS.PROJECTS_DB_SIZES_MEASURE_AGAIN)}
      </button>
      <CompactButton sizes={ready()} running={props.running} compact={props.compact} />
      <button
        type="button"
        class={styles.button}
        disabled={ready() === undefined}
        onClick={() => {
          const table = ready();
          if (table !== undefined) copier.copy(asText(table));
        }}
      >
        {copier.state() === COPY.copied
          ? t(I18N_KEYS.PROJECTS_DB_SIZES_COPIED)
          : t(I18N_KEYS.PROJECTS_DB_SIZES_COPY)}
      </button>
    </div>
  );
}

/** The head: the three figures, once the file is measured. */
function Figures(props: { row: ProjectRow; answer: DatabaseSizesAnswer }) {
  return (
    <>
      <div class={styles.figures}>
        <Figure
          label={t(I18N_KEYS.PROJECTS_DB_SIZES_FILE)}
          bytes={
            props.row.database?.size_bytes ?? props.answer.used_bytes + props.answer.free_bytes
          }
        />
        <Figure label={t(I18N_KEYS.PROJECTS_DB_SIZES_USED)} bytes={props.answer.used_bytes} />
        <Figure label={t(I18N_KEYS.PROJECTS_DB_SIZES_FREE)} bytes={props.answer.free_bytes} />
      </div>
      <p class={styles.note}>{t(I18N_KEYS.PROJECTS_DB_SIZES_SUM_HINT)}</p>
    </>
  );
}

/** The head: the title and the button that closes the dialog. */
function Head(props: {
  name: string;
  onClose: () => void;
  closeRef: (el: HTMLButtonElement) => void;
}) {
  return (
    <div class={styles.head}>
      <h2 id={DB_SIZES_DIALOG_TITLE_ID} class={styles.title}>
        {t(I18N_KEYS.PROJECTS_DB_SIZES_TITLE, { name: props.name })}
      </h2>
      <button type="button" class={styles.button} ref={props.closeRef} onClick={props.onClose}>
        {t(I18N_KEYS.PROJECTS_DB_SIZES_CLOSE)}
      </button>
    </div>
  );
}

/** The measurement of the file and the shrinking of it, which measures again when it is done. */
function createSizes(project: () => number) {
  const [round, setRound] = createSignal(0);
  const [answer] = createResource(round, () =>
    runCommand<DatabaseSizesAnswer>(COMMAND_DATABASE_SIZES, { project: project() }),
  );
  const again = () => setRound(round() + 1);
  return { answer, again, compact: createCompact(project, again) };
}

/** The dialog with the room every table and index of the file of a project takes (console:
 * `db-sizes`, issue #923, mock 51 variant B). It measures when it opens, which reads every page and
 * takes minutes for a large file, and can measure again. */
export function DatabaseSizesDialog(props: { row: ProjectRow; onClose: () => void }) {
  let dialog: HTMLDivElement | undefined;
  let close: HTMLButtonElement | undefined;
  const { answer, again, compact } = createSizes(() => props.row.id);
  useLayer(() => true);
  useKeydown((event) => {
    if (event.key === CANCEL_KEY) {
      props.onClose();
    }
  });
  useDialogFocus(
    () => dialog,
    () => close,
  );
  return (
    <Modal
      labelledBy={DB_SIZES_DIALOG_TITLE_ID}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <Head name={props.row.name} onClose={props.onClose} closeRef={(el) => (close = el)} />
      <Show when={answer.error ? undefined : answer.latest}>
        {(table) => <Figures row={props.row} answer={table()} />}
      </Show>
      <Body answer={answer} />
      <CompactStatus state={compact.state()} />
      <Foot answer={answer} running={props.row.running} onAgain={again} compact={compact} />
    </Modal>
  );
}
