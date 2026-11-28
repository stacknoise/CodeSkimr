import { createMemo, createResource, createSignal, For, Show } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths, RestHead } from "../../shared/table/ResizableHead";
import { SortHead } from "../../shared/table/SortHead";
import type { SortState } from "../../shared/table/sort";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { failed } from "../explorer/failure";
import { clearJump, showInExplorer } from "../change/jump";
import { JumpMissing } from "../change/JumpMissing";
import { count, languageName } from "../projects/format";
import type { ProjectRow } from "../projects/types";
import { COMMAND_SYNTAX_ERRORS, SYNTAX_COLUMNS, SYNTAX_TABLE_KEY } from "./consts";
import { sortSyntaxFiles } from "./syntaxOrder";
import type { SyntaxErrorFile, SyntaxErrorsAnswer } from "./types";
import styles from "./SyntaxErrors.module.css";

const columns = createTableColumns(
  SYNTAX_TABLE_KEY,
  SYNTAX_COLUMNS.map((column) => column.id),
);

/** The first symbol of a file as a button that shows it in the explorer. A file the parser found no
 * symbol in has nothing to show: the button is off, with the reason as its tooltip. */
function JumpCell(props: { project: number; file: SyntaxErrorFile }) {
  return (
    <Show
      when={props.file.symbol}
      fallback={
        <button
          type="button"
          class={styles.jump}
          disabled
          title={t(I18N_KEYS.SCAN_SYNTAX_NO_SYMBOL)}
        >
          {t(I18N_KEYS.SCAN_UNAVAILABLE)}
        </button>
      }
    >
      {(symbol) => (
        <button
          type="button"
          class={styles.jump}
          title={t(I18N_KEYS.CHANGE_JUMP_OPEN, { name: symbol().name })}
          onClick={() => void showInExplorer(props.project, symbol().name, symbol().kind)}
        >
          {symbol().name}
        </button>
      )}
    </Show>
  );
}

function Row(props: { project: number; file: SyntaxErrorFile }) {
  return (
    <tr>
      <td class={styles.path} title={props.file.path}>
        {props.file.path}
      </td>
      <td>{languageName(props.file.language)}</td>
      <td class={styles.number}>{count(props.file.loc, currentLanguage())}</td>
      <td>
        <JumpCell project={props.project} file={props.file} />
      </td>
      <td />
    </tr>
  );
}

function Table(props: { project: number; files: readonly SyntaxErrorFile[] }) {
  const [sort, setSort] = createSignal<SortState | null>(null);
  const sorted = createMemo(() => sortSyntaxFiles(props.files, currentLanguage(), sort()));
  return (
    <div class={styles.wrap}>
      <table class={styles.table} style={columns.style()}>
        <ColumnWidths columns={columns} />
        <thead>
          <tr>
            <For each={SYNTAX_COLUMNS}>
              {(column) => (
                <SortHead
                  columns={columns}
                  id={column.id}
                  label={t(column.label)}
                  sort={sort()}
                  numeric={column.number}
                  numberClass={styles.number}
                  onSort={setSort}
                />
              )}
            </For>
            <RestHead columns={columns} />
          </tr>
        </thead>
        <tbody>
          <For each={sorted()}>{(file) => <Row project={props.project} file={file} />}</For>
        </tbody>
      </table>
    </div>
  );
}

/** The files the newest scan read with syntax errors (`PRS-103`, ADR 0122): a table that sorts by
 * every column and has a handle for every width, and a button per file that shows its first symbol
 * in the explorer. Nothing if there is none; a list that could not be read is said with its code. */
export function SyntaxErrors(props: { row: ProjectRow }) {
  const source = createMemo(() => ({
    project: props.row.id,
    snapshot: props.row.scan?.snapshot ?? null,
    running: props.row.running,
  }));
  const [answer] = createResource(source, (input) => {
    clearJump();
    return runCommand<SyntaxErrorsAnswer>(COMMAND_SYNTAX_ERRORS, { project: input.project });
  });
  const files = () => (answer.error ? [] : (answer.latest?.files ?? []));
  const failure = () => (answer.error ? failed(answer.error) : null);
  return (
    <>
      <Show when={failure()}>
        {(problem) => (
          <NoticeBox
            alert
            text={
              problem().code === null
                ? t(I18N_KEYS.SCAN_SYNTAX_FAILED)
                : errorText(problem().code as ErrorCode)
            }
            code={problem().code}
          />
        )}
      </Show>
      <Show when={files().length > 0}>
        <section class={styles.card} aria-label={t(I18N_KEYS.SCAN_SYNTAX_TITLE)}>
          <div class={styles.title}>
            {t(I18N_KEYS.SCAN_SYNTAX_TITLE)} · {count(files().length, currentLanguage())}
          </div>
          <div class={styles.note}>{t(I18N_KEYS.SCAN_SYNTAX_HINT)}</div>
          <Table project={props.row.id} files={files()} />
          <JumpMissing noteClass={styles.note} alertClass={styles.alert} />
        </section>
      </Show>
    </>
  );
}
