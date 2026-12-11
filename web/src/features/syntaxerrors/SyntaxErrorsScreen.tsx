import { createMemo, createSignal, For, type JSX, Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { currentLanguage, errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { uiConfig } from "../../shared/settings/ui-config";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import { SortHead } from "../../shared/table/SortHead";
import type { SortState } from "../../shared/table/sort";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { JumpMissing } from "../change/JumpMissing";
import { splitName } from "../change/names";
import { clearJump, showSymbolInExplorer } from "../change/jump";
import { openPlaceInEditor } from "../explorer/editor";
import { failed } from "../explorer/failure";
import { count, languageName } from "../projects/format";
import { projects } from "../projects/projects";
import type { ProjectRow } from "../projects/types";
import {
  HIDE_TESTS_BY_DEFAULT,
  SYNTAX_COLUMNS,
  SYNTAX_PLACE_COLUMNS,
  SYNTAX_TABLE_KEY,
} from "../scan/consts";
import type { SyntaxErrorFile, SyntaxProblem } from "../scan/types";
import { Icon } from "../../shared/ui/Icon";
import { OPEN_ICON } from "../conventions/consts";
import { Code } from "../../shared/code/Code";
import { BareButton, Button } from "../../shared/ui/Button";
import { problemText } from "./problemText";
import { createSyntaxErrors } from "./syntaxList";
import { sortSyntaxFiles } from "./syntaxOrder";
import styles from "./SyntaxErrorsScreen.module.css";
import { ActionHead } from "../../shared/table/ActionHead";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";

const columns = createTableColumns(
  SYNTAX_TABLE_KEY,
  SYNTAX_COLUMNS.map((column) => column.id),
  true,
);

/** The line the editor opens a file at when no problem place is stored (a scan from before). */
const FIRST_LINE = 1;

/** The symbol of a file as a button that shows it in the explorer. A file the parser found no
 * symbol in has nothing to show, and while a scan runs the list belongs to the scan before: the
 * button is off then, with the reason as its tooltip. */
function JumpCell(props: { project: number; file: SyntaxErrorFile; running: boolean }) {
  return (
    <Show
      when={props.file.symbol}
      fallback={
        <BareButton class={styles.jump} disabled title={t(I18N_KEYS.SCAN_SYNTAX_NO_SYMBOL)}>
          {t(I18N_KEYS.SCAN_UNAVAILABLE)}
        </BareButton>
      }
    >
      {(symbol) => (
        <BareButton
          class={styles.jump}
          disabled={props.running}
          title={t(props.running ? I18N_KEYS.SCAN_SYNTAX_RUNNING : I18N_KEYS.CHANGE_JUMP_OPEN, {
            name: symbol().name,
          })}
          onClick={() =>
            void showSymbolInExplorer(props.project, {
              ...symbol(),
              line: props.file.problems[0]?.line ?? null,
            })
          }
        >
          {splitName(symbol().name).short}
        </BareButton>
      )}
    </Show>
  );
}

/** The button that opens the file in the editor of the settings. It is off while the editor is not
 * known, and says why. */
function EditorButton(props: { project: number; file: SyntaxErrorFile }) {
  const ready = () => uiConfig() !== null;
  return (
    <Button
      icon
      disabled={!ready()}
      aria-label={t(I18N_KEYS.SCAN_SYNTAX_EDITOR)}
      title={t(
        ready() ? I18N_KEYS.SCAN_SYNTAX_EDITOR_HINT : I18N_KEYS.SCAN_SYNTAX_EDITOR_UNAVAILABLE,
      )}
      onClick={() =>
        openPlaceInEditor(
          props.project,
          props.file.path,
          props.file.problems[0]?.line ?? FIRST_LINE,
        )
      }
    >
      <Icon name={OPEN_ICON} />
    </Button>
  );
}

/** The three cells of one problem: its line, what is wrong and the line of code with the colours of
 * the language of the file. A file without a stored place (scan from before) says so. */
function ProblemCells(props: {
  path: string;
  problem: SyntaxProblem | undefined;
  extra?: JSX.Element;
}) {
  return (
    <Show
      when={props.problem}
      fallback={
        <>
          <td />
          <td class={styles.note}>{t(I18N_KEYS.SCAN_SYNTAX_PROBLEM_UNKNOWN)}</td>
          <td />
        </>
      }
    >
      {(problem) => (
        <>
          <td class={styles.number}>{problem().line}</td>
          <td title={`${problem().line}:${problem().column}`}>
            {problemText(problem())} {props.extra}
          </td>
          <td class={styles.code} title={problem().snippet}>
            <Code path={props.path} text={problem().snippet.trimStart()} />
          </td>
        </>
      )}
    </Show>
  );
}

/** The button that shows the other problems of a file, or hides them again. */
function MoreButton(props: { count: number; open: boolean; onToggle: () => void }) {
  return (
    <Button
      small
      title={t(I18N_KEYS.SCAN_SYNTAX_MORE_HINT)}
      aria-expanded={props.open}
      onClick={props.onToggle}
    >
      {props.open
        ? t(I18N_KEYS.SCAN_SYNTAX_LESS)
        : t(I18N_KEYS.SCAN_SYNTAX_MORE, { count: props.count })}
    </Button>
  );
}

/** The rows of the other problems of a file, under the row of the file. */
function MoreRows(props: { file: SyntaxErrorFile }) {
  return (
    <For each={props.file.problems.slice(1)}>
      {(problem) => (
        <tr class={styles.more}>
          <td colSpan={SYNTAX_PLACE_COLUMNS} />
          <ProblemCells path={props.file.path} problem={problem} />
          <td />
        </tr>
      )}
    </For>
  );
}

function Row(props: { project: number; file: SyntaxErrorFile; running: boolean }) {
  const [open, setOpen] = createSignal(false);
  const others = () => props.file.problems.length - 1;
  return (
    <>
      <tr>
        <td title={props.file.symbol?.name}>
          <JumpCell project={props.project} file={props.file} running={props.running} />
        </td>
        <td class={styles.path} title={props.file.path}>
          {props.file.path}
        </td>
        <td>{languageName(props.file.language)}</td>
        <td class={styles.number}>{count(props.file.loc, currentLanguage())}</td>
        <ProblemCells
          path={props.file.path}
          problem={props.file.problems[0]}
          extra={
            <Show when={others() > 0}>
              <MoreButton count={others()} open={open()} onToggle={() => setOpen(!open())} />
            </Show>
          }
        />
        <td class={styles.actionCell}>
          <EditorButton project={props.project} file={props.file} />
        </td>
      </tr>
      <Show when={open()}>
        <MoreRows file={props.file} />
      </Show>
    </>
  );
}

function Table(props: { project: number; files: readonly SyntaxErrorFile[]; running: boolean }) {
  const [sort, setSort] = createSignal<SortState | null>(null);
  const sorted = createMemo(() => sortSyntaxFiles(props.files, currentLanguage(), sort()));
  return (
    <div class={styles.wrap}>
      <table class={styles.table} {...columns.attrs()}>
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
            <ActionHead />
          </tr>
        </thead>
        <tbody>
          <For each={sorted()}>
            {(file) => <Row project={props.project} file={file} running={props.running} />}
          </For>
        </tbody>
      </table>
    </div>
  );
}

/** The switch that hides the files of test folders, with how many there are. */
function TestsToggle(props: { hidden: boolean; tests: number; onChange: (on: boolean) => void }) {
  return (
    <ToggleSwitch
      class={styles.toggle}
      title={t(I18N_KEYS.SCAN_SYNTAX_HIDE_TESTS_HINT)}
      checked={props.hidden}
      onChange={props.onChange}
    >
      {t(I18N_KEYS.SCAN_SYNTAX_HIDE_TESTS, { count: count(props.tests, currentLanguage()) })}
    </ToggleSwitch>
  );
}

/** A list that could not be read, said with its code. */
function ListFailure(props: { error: unknown }) {
  const problem = () => failed(props.error);
  return (
    <NoticeBox
      alert
      text={
        problem().code === null
          ? t(I18N_KEYS.SCAN_SYNTAX_FAILED)
          : errorText(problem().code as ErrorCode)
      }
      code={problem().code}
    />
  );
}

/** The list of the files the newest scan of the project read with syntax errors (`PRS-103`,
 * ADR 0122); a list that could not be read is said with its code. */
function List(props: { row: ProjectRow }) {
  const answer = createSyntaxErrors(() => props.row, clearJump);
  const [hideTests, setHideTests] = createSignal(HIDE_TESTS_BY_DEFAULT);
  const all = () => (answer.error ? [] : (answer.latest?.files ?? []));
  const tests = () => all().filter((file) => file.test).length;
  const files = () => (hideTests() ? all().filter((file) => !file.test) : all());
  return (
    <>
      <Show when={answer.error}>{(error) => <ListFailure error={error()} />}</Show>
      <Show when={!answer.loading && !answer.error && all().length === 0}>
        <p class={styles.note}>{t(I18N_KEYS.SCAN_SYNTAX_NONE)}</p>
      </Show>
      <Show when={tests() > 0}>
        <TestsToggle hidden={hideTests()} tests={tests()} onChange={setHideTests} />
      </Show>
      <Show when={all().length > 0 && files().length === 0}>
        <p class={styles.note}>{t(I18N_KEYS.SCAN_SYNTAX_ONLY_TESTS)}</p>
      </Show>
      <Show when={files().length > 0}>
        <section class={styles.card} aria-label={t(I18N_KEYS.SCAN_SYNTAX_TITLE)}>
          <div class={styles.title}>
            {t(I18N_KEYS.SCAN_SYNTAX_TITLE)} · {count(files().length, currentLanguage())}
          </div>
          <Table project={props.row.id} files={files()} running={props.row.running} />
          <JumpMissing noteClass={styles.note} alertClass={styles.alert} />
        </section>
      </Show>
    </>
  );
}

/** The screen "Syntax errors": the files the newest scan read with syntax errors, a table that
 * sorts by every column and has a handle for every width, a button per file with a symbol that
 * shows it in the explorer, and one that opens the file in the editor. */
export function SyntaxErrorsScreen() {
  const row = () => projects().find((candidate) => candidate.id === activeProject());
  return (
    <>
      <header>
        <h1>{t(I18N_KEYS.SYNTAX_TITLE)}</h1>
        <p class={styles.sub}>{t(I18N_KEYS.SCAN_SYNTAX_HINT)}</p>
      </header>
      <Show when={row()} fallback={<p class={styles.note}>{t(I18N_KEYS.SYNTAX_NO_PROJECT)}</p>}>
        {(shown) => <List row={shown()} />}
      </Show>
    </>
  );
}
