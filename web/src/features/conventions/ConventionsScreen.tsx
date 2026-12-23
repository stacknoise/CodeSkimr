import { createEffect, For, on, onCleanup, Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { currentLanguage, errorText, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { FoldSummary } from "../../shared/ui/FoldSummary";
import { activeProject } from "../../shared/project/active";
import { uiConfig } from "../../shared/settings/ui-config";
import { ActionHead } from "../../shared/table/ActionHead";
import { createTableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import type { SortState } from "../../shared/table/sort";
import { SortHead } from "../../shared/table/SortHead";
import { LoadFailure } from "../../shared/ui/LoadFailure";
import { Icon } from "../../shared/ui/Icon";
import { Pill } from "../../shared/ui/Pill";
import { TabBar } from "../../shared/ui/TabBar";
import { TONE } from "../../shared/ui/consts";
import { showComparison } from "../compare/compare";
import { openPlaceInEditor } from "../explorer/editor";
import { splitName } from "../change/names";
import { showInExplorer } from "../rules/jump";
import { SOURCE_KIND } from "../projects/consts";
import { count } from "../projects/format";
import { projectLanguages } from "../projects/languages";
import { projects } from "../projects/projects";
import {
  COLUMN,
  CODE,
  COMPARE_ICON,
  COLUMNS,
  CONVENTIONS_TABLE_KEY,
  FINDINGS_SEARCH_PAUSE_MS,
  DEFAULT_SORT,
  NUMBER_COLUMNS,
  OPEN_ICON,
  CHIP_GAP,
  TAB,
  TAB_ID_PREFIX,
  type Column,
} from "./consts";
import {
  checkedBeforeLastScan,
  conventionsAnswer,
  conventionsCheckedAt,
  conventionsFailure,
  conventionsRunning,
  newTotal,
  runConventionsCheck,
  showKnown,
} from "./conventions";
import { BaselineStrip } from "./BaselineStrip";
import { CopyMarkdownButton, SaveSarifButton } from "./ExportButtons";
import { shownTab, showTab } from "./tab";
import { createCopier } from "../../shared/ui/copier";
import { COPY } from "../../shared/ui/consts";
import { Button, LinkButton, PrimaryButton } from "../../shared/ui/Button";
import { measureText, siteLines } from "./measure";
import { FindingsFilter, findingFilter, setFindingFilter } from "./FindingsFilter";
import {
  findingRows,
  findingRules,
  findingSeverities,
  findingsFailure,
  findingsListed,
  findingsLoading,
  findingsShown,
  hasMoreFindings,
  loadFindings,
  loadMoreFindings,
  type FindingsQuestion,
} from "./findingsWindow";
import { RulesTable } from "./RulesTable";
import { SEVERITY_LABEL, SEVERITY_TONE, severityCounts } from "./severity";
import { sortFindingsBy, sortOfFindings, sortOfRules, sortRulesBy } from "./view";
import {
  readConventionsAddress,
  writeConventionsAddress,
  type ConventionsAddress,
} from "./address";
import type { SymbolRef } from "../rules/types";
import type { ConventionsOut, CopiedPlace, Finding } from "./types";
import styles from "./ConventionsScreen.module.css";

const columns = createTableColumns(CONVENTIONS_TABLE_KEY, COLUMNS, true);

/** The project that is shown, as the list of projects knows it. */
const shownProject = () => projects().find((row) => row.id === activeProject());

/** The head of a column of the table of findings. */
function Head(props: { column: Column; label: MessageKey; tip?: MessageKey }) {
  return (
    <SortHead
      columns={columns}
      id={props.column}
      label={t(props.label)}
      title={props.tip ? t(props.tip) : undefined}
      sort={sortOfFindings()}
      numeric={NUMBER_COLUMNS.includes(props.column)}
      numberClass={styles.measureHead}
      onSort={sortFindingsBy}
    />
  );
}

/** The head row of the table of findings. */
function Heads() {
  return (
    <thead>
      <tr>
        <Head column={COLUMN.rule} label={I18N_KEYS.CONVENTIONS_COL_RULE} />
        <Head column={COLUMN.symbol} label={I18N_KEYS.CONVENTIONS_COL_SYMBOL} />
        <Head
          column={COLUMN.owner}
          label={I18N_KEYS.CONVENTIONS_COL_OWNER}
          tip={I18N_KEYS.CONVENTIONS_COL_OWNER_HINT}
        />
        <Head column={COLUMN.path} label={I18N_KEYS.CONVENTIONS_COL_PATH} />
        <Head column={COLUMN.line} label={I18N_KEYS.CONVENTIONS_COL_LINE} />
        <Head
          column={COLUMN.measure}
          label={I18N_KEYS.CONVENTIONS_COL_MEASURE}
          tip={I18N_KEYS.CONVENTIONS_COL_MEASURE_HINT}
        />
        <Head column={COLUMN.targetOwner} label={I18N_KEYS.CONVENTIONS_COL_TARGET_OWNER} />
        <Head column={COLUMN.targetPath} label={I18N_KEYS.CONVENTIONS_COL_TARGET_PATH} />
        <Head column={COLUMN.targetLine} label={I18N_KEYS.CONVENTIONS_COL_TARGET_LINE} />
        <ActionHead />
      </tr>
    </thead>
  );
}

/** The icon button that opens the file of a finding in the editor of the settings. Its name for
 * screen readers is "Open", its tooltip says what it does. It is off while the editor is not known,
 * and says why. */
function OpenButton(props: { project: number; finding: Finding }) {
  const ready = () => uiConfig() !== null;
  return (
    <Button
      icon
      disabled={!ready()}
      aria-label={t(I18N_KEYS.CONVENTIONS_OPEN)}
      title={t(ready() ? I18N_KEYS.CONVENTIONS_OPEN_HINT : I18N_KEYS.CONVENTIONS_OPEN_UNAVAILABLE)}
      onClick={() => openPlaceInEditor(props.project, props.finding.path, props.finding.line)}
    >
      <Icon name={OPEN_ICON} />
    </Button>
  );
}

/** The icon button "Compare" of a finding of duplicated code (CHK-102): it shows the place of the
 * copy and the place of the original side by side, without the search. Other findings have no
 * second place, so it is off for them and says why. */
function CompareButton(props: { finding: Finding }) {
  const original = () =>
    props.finding.code === CODE.duplicate ? props.finding.duplicate_of : null;
  return (
    <Button
      icon
      aria-label={t(I18N_KEYS.CONVENTIONS_COMPARE)}
      disabled={original() === null}
      title={t(
        original() === null
          ? I18N_KEYS.CONVENTIONS_COMPARE_ONLY_DUPLICATES
          : I18N_KEYS.CONVENTIONS_COMPARE_HINT,
      )}
      onClick={() => {
        const other = original();
        if (other !== null) {
          showComparison(
            {
              path: props.finding.path,
              first_line: props.finding.line,
              last_line: props.finding.end_line,
            },
            { path: other.path, first_line: other.line, last_line: other.end_line },
          );
        }
      }}
    >
      <Icon name={COMPARE_ICON} />
    </Button>
  );
}

/** The name of the function of a finding as a button in the look of a link: it shows the function
 * in the explorer (UI principle: only the name leads there). It is off if the last scan does not
 * know the function, and says why. */
function SymbolLink(props: {
  project: number;
  name: string;
  symbolRef: SymbolRef | null | undefined;
  line: number;
}) {
  const symbol = () => props.symbolRef ?? null;
  return (
    <LinkButton
      class={styles.nameLink}
      disabled={symbol() === null}
      title={t(
        symbol() === null
          ? I18N_KEYS.CONVENTIONS_EXPLORER_GONE
          : I18N_KEYS.CONVENTIONS_EXPLORER_HINT,
      )}
      onClick={() => {
        const found = symbol();
        if (found !== null) {
          void showInExplorer(props.project, props.name, found, props.line);
        }
      }}
    >
      {splitName(props.name).short}
    </LinkButton>
  );
}

/** The function of a finding as a link into the explorer. */
function FindingSymbol(props: { project: number; finding: Finding }) {
  return (
    <SymbolLink
      project={props.project}
      name={props.finding.symbol}
      symbolRef={props.finding.symbol_ref}
      line={props.finding.site_lines?.[0] ?? props.finding.line}
    />
  );
}

/** What a copy copies: the function as a link into the explorer, in one line. Its path, file and
 * line have their own columns. */
function CopiedFunction(props: { project: number; of: CopiedPlace }) {
  return (
    <div class={styles.copied}>
      {CHIP_GAP}
      <SymbolLink
        project={props.project}
        name={props.of.symbol}
        symbolRef={props.of.symbol_ref}
        line={props.of.line}
      />
    </div>
  );
}

/** The three cells of the function a finding copies: its path, its file and its line. They stay
 * empty for a finding that copies nothing. */
function TargetCells(props: { of: CopiedPlace | null }) {
  const owner = () => (props.of === null ? "" : splitName(props.of.symbol).owner);
  return (
    <>
      <td class={styles.owner} title={props.of?.symbol}>
        {owner()}
      </td>
      <td class={styles.path} title={props.of?.path}>
        {props.of?.path}
      </td>
      <td class={styles.mono}>{props.of?.line}</td>
    </>
  );
}

/** The lines of the single literals or references of a finding, folded away: each line opens the
 * file at that line in the editor of the settings. Findings without such lines show nothing. */
function Sites(props: { project: number; finding: Finding }) {
  const lines = () => siteLines(props.finding);
  const ready = () => uiConfig() !== null;
  return (
    <Show when={lines().length > 0}>
      <details class={styles.sites}>
        <FoldSummary>{t(I18N_KEYS.CONVENTIONS_SITES, { count: lines().length })}</FoldSummary>
        <div class={styles.siteList}>
          <For each={lines()}>
            {(line) => (
              <Button
                small
                disabled={!ready()}
                title={t(
                  ready()
                    ? I18N_KEYS.CONVENTIONS_SITE_HINT
                    : I18N_KEYS.CONVENTIONS_OPEN_UNAVAILABLE,
                  { line },
                )}
                onClick={() => openPlaceInEditor(props.project, props.finding.path, line)}
              >
                {line}
              </Button>
            )}
          </For>
        </div>
      </details>
    </Show>
  );
}

/** The cell with the buttons of a finding: compare the places, open the file. */
function RowActions(props: { project: number; finding: Finding }) {
  return (
    <td class={styles.actionCell}>
      <div class={styles.rowActions}>
        <CompareButton finding={props.finding} />
        <OpenButton project={props.project} finding={props.finding} />
      </div>
    </td>
  );
}

/** The cell of the rule: the chips of the baseline, the code and the severity, and what the rule says. */
function RuleCell(props: { finding: Finding }) {
  return (
    <td>
      <Show when={props.finding.known === true}>
        <Pill tone={TONE.neutral} compact>
          {t(I18N_KEYS.CONVENTIONS_BASELINE_CHIP)}
        </Pill>
        {CHIP_GAP}
      </Show>
      <Pill
        tone={SEVERITY_TONE[props.finding.severity]}
        compact
        title={errorText(props.finding.code as ErrorCode)}
      >
        {props.finding.code}
      </Pill>
      {CHIP_GAP}
      <Pill tone={SEVERITY_TONE[props.finding.severity]} compact>
        {t(SEVERITY_LABEL[props.finding.severity])}
      </Pill>
      <div class={styles.detail}>{errorText(props.finding.code as ErrorCode)}</div>
    </td>
  );
}

function Row(props: { project: number; finding: Finding }) {
  return (
    <tr class={props.finding.known === true ? styles.knownRow : undefined}>
      <RuleCell finding={props.finding} />
      <td class={styles.mono} title={props.finding.symbol}>
        <FindingSymbol project={props.project} finding={props.finding} />
      </td>
      <td class={styles.owner} title={splitName(props.finding.symbol).owner}>
        {splitName(props.finding.symbol).owner}
      </td>
      <td class={styles.path} title={props.finding.path}>
        {props.finding.path}
      </td>
      <td class={styles.mono}>{props.finding.line}</td>
      <td class={styles.measureCell}>
        {measureText(props.finding)}
        <Show when={props.finding.duplicate_of}>
          {(of) => <CopiedFunction project={props.project} of={of()} />}
        </Show>
        <Sites project={props.project} finding={props.finding} />
      </td>
      <TargetCells of={props.finding.duplicate_of} />
      <RowActions project={props.project} finding={props.finding} />
    </tr>
  );
}

/** The question the table asks the server: the filter, the sort and whether known findings count. */
function questionOf(project: number): FindingsQuestion {
  return {
    project,
    filter: findingFilter(),
    sort: sortOfFindings(),
    showKnown: showKnown(),
  };
}

/** Keeps the findings of the table in step with the question: a new check, a filter, a sort or the
 * switch of the known findings asks the server for the first window again, and the text of the
 * search waits for a short pause first (ADR 0244). */
function keepFindingsLoaded(props: { project: number; answer: ConventionsOut }): void {
  createEffect(
    on(
      [
        () => props.answer,
        () => findingFilter().rule,
        () => findingFilter().severity,
        () => findingFilter().language,
        sortOfFindings,
        showKnown,
      ],
      () => void loadFindings(questionOf(props.project)),
    ),
  );
  createEffect(
    on(
      () => findingFilter().text,
      () => {
        const pause = setTimeout(
          () => void loadFindings(questionOf(props.project)),
          FINDINGS_SEARCH_PAUSE_MS,
        );
        onCleanup(() => clearTimeout(pause));
      },
      { defer: true },
    ),
  );
}

/** The button that loads the next window of findings, and how many of them are listed. */
function MoreFindings(props: { project: number }) {
  return (
    <Show when={hasMoreFindings()}>
      <p class={styles.note} role="status">
        {t(I18N_KEYS.CONVENTIONS_MORE, { loaded: findingRows().length, shown: findingsShown() })}
        {CHIP_GAP}
        <Button
          disabled={findingsLoading()}
          onClick={() => void loadMoreFindings(questionOf(props.project))}
        >
          {t(I18N_KEYS.CONVENTIONS_LOAD_MORE)}
        </Button>
      </p>
    </Show>
  );
}

/** The findings, as a table that can be sorted and whose columns can be widened. The server
 * filters, sorts and cuts them, so the table holds only the windows asked for. */
function Findings(props: { project: number; answer: ConventionsOut }) {
  keepFindingsLoaded(props);
  return (
    <>
      <FindingsFilter
        rules={findingRules()}
        severities={findingSeverities()}
        languages={projectLanguages(props.project)}
        shown={findingsShown()}
        listed={findingsListed()}
      />
      <LoadFailure failure={findingsFailure()} fallback={I18N_KEYS.CONVENTIONS_FAILED} />
      <Show
        when={findingRows().length > 0}
        fallback={
          <Show when={!findingsLoading() && findingsFailure() === null}>
            <p class={styles.note}>{t(I18N_KEYS.CONVENTIONS_FILTER_NONE)}</p>
          </Show>
        }
      >
        <div class={styles.wrap}>
          <table
            class={styles.table}
            {...columns.attrs()}
            aria-label={t(I18N_KEYS.CONVENTIONS_TABLE_LABEL)}
          >
            <ColumnWidths columns={columns} />
            <Heads />
            <tbody>
              <For each={findingRows()}>
                {(finding) => <Row project={props.project} finding={finding} />}
              </For>
            </tbody>
          </table>
        </div>
        <MoreFindings project={props.project} />
      </Show>
    </>
  );
}

/** One number of the strip above the findings, with what it counts. */
function Figure(props: {
  value: number;
  label: MessageKey;
  tone?: typeof TONE.bad | typeof TONE.warn;
}) {
  const toned = () => {
    if (props.value === 0) return styles.figureValue;
    return props.tone === TONE.warn ? styles.figureWarn : styles.figureBad;
  };
  return (
    <div class={styles.figure}>
      <span class={props.tone === undefined ? styles.figureValue : toned()}>
        {count(props.value, currentLanguage())}
      </span>
      <span class={styles.figureLabel}>{t(props.label)}</span>
    </div>
  );
}

/** The new findings of the strip, counted by severity (mock 71, variant A): errors in red,
 * warnings in orange, notes plain. */
function SeverityFigures(props: { answer: ConventionsOut }) {
  const counts = () => severityCounts(props.answer.by_severity);
  return (
    <>
      <Figure value={counts().error} label={I18N_KEYS.CONVENTIONS_FIGURE_ERRORS} tone={TONE.bad} />
      <Figure
        value={counts().warning}
        label={I18N_KEYS.CONVENTIONS_FIGURE_WARNINGS}
        tone={TONE.warn}
      />
      <Figure value={counts().info} label={I18N_KEYS.CONVENTIONS_FIGURE_NOTES} />
    </>
  );
}

/** Files that could not be analysed and rules that were not checked: what a clean result does not
 * say. */
function Gaps(props: { answer: ConventionsOut }) {
  return (
    <>
      <Show when={props.answer.not_checked.length > 0}>
        <p class={styles.note}>
          {t(I18N_KEYS.CONVENTIONS_NOT_CHECKED_TITLE)} {props.answer.not_checked.join(", ")}
        </p>
        <For each={props.answer.not_checked_languages}>
          {(row) => (
            <p class={styles.note}>{t(I18N_KEYS.CONVENTIONS_NOT_CHECKED_LANGUAGE, { ...row })}</p>
          )}
        </For>
      </Show>
      <Show when={props.answer.unchecked.length > 0}>
        <details class={styles.note}>
          <FoldSummary>{t(I18N_KEYS.CONVENTIONS_UNCHECKED_TITLE)}</FoldSummary>
          <For each={props.answer.unchecked}>
            {(file) => (
              <div class={styles.mono}>
                {file.path} {file.code}
              </div>
            )}
          </For>
        </details>
      </Show>
    </>
  );
}

/** The result of the last check. */
function Result(props: { project: number; answer: ConventionsOut }) {
  return (
    <>
      <div class={styles.summary}>
        <Figure value={props.answer.files_checked} label={I18N_KEYS.CONVENTIONS_FIGURE_FILES} />
        <SeverityFigures answer={props.answer} />
        <Show when={props.answer.known > 0}>
          <Figure value={props.answer.known} label={I18N_KEYS.CONVENTIONS_FIGURE_KNOWN} />
        </Show>
        <Figure
          value={props.answer.unchecked.length}
          label={I18N_KEYS.CONVENTIONS_FIGURE_UNCHECKED}
        />
      </div>
      <BaselineStrip project={props.project} answer={props.answer} />
      <Show
        when={newTotal(props.answer) > 0 || (showKnown() && props.answer.known > 0)}
        fallback={
          <p class={styles.note} role="status">
            {t(I18N_KEYS.CONVENTIONS_CLEAN, { count: props.answer.files_checked })}
          </p>
        }
      >
        <Findings project={props.project} answer={props.answer} />
      </Show>
      <Gaps answer={props.answer} />
    </>
  );
}

/** When the last check was done. */
function CheckedAt() {
  return (
    <Show when={conventionsCheckedAt()}>
      {(at) => (
        <span class={styles.checkedAt}>
          {t(
            checkedBeforeLastScan()
              ? I18N_KEYS.CONVENTIONS_CHECKED_AT_OLDER
              : I18N_KEYS.CONVENTIONS_CHECKED_AT,
            { time: at().toLocaleTimeString(currentLanguage()) },
          )}
        </span>
      )}
    </Show>
  );
}

/** The button that starts the check, the folder it reads and the button that copies the result. */
function Toolbar(props: { project: number }) {
  return (
    <div class={styles.toolbar}>
      <PrimaryButton
        disabled={conventionsRunning()}
        title={t(I18N_KEYS.CONVENTIONS_RUN_HINT)}
        onClick={() => void runConventionsCheck(props.project)}
      >
        {t(conventionsRunning() ? I18N_KEYS.CONVENTIONS_RUNNING : I18N_KEYS.CONVENTIONS_RUN)}
      </PrimaryButton>
      <Show when={shownProject()?.kind === SOURCE_KIND.folder ? shownProject() : undefined}>
        {(row) => (
          <span class={styles.folder}>
            {t(I18N_KEYS.CONVENTIONS_FOLDER, { folder: row().location })}
          </span>
        )}
      </Show>
      <span class={styles.spacer} />
      <CheckedAt />
      <CopyMarkdownButton project={props.project} />
      <SaveSarifButton project={props.project} />
    </div>
  );
}

/** The tab bar: the result of the check and the rules with their limits. */
function Tabs() {
  return (
    <TabBar
      idPrefix={TAB_ID_PREFIX}
      label={t(I18N_KEYS.CONVENTIONS_TABS_LABEL)}
      current={shownTab()}
      onSelect={showTab}
      tabs={[
        { id: TAB.check, label: t(I18N_KEYS.CONVENTIONS_TAB_CHECK) },
        { id: TAB.rules, label: t(I18N_KEYS.CONVENTIONS_TAB_RULES) },
      ]}
    />
  );
}

/** The tab "Check": the button, the failure and the result of the last check. */
function CheckTab(props: { project: number }) {
  return (
    <>
      <Toolbar project={props.project} />
      <LoadFailure failure={conventionsFailure()} fallback={I18N_KEYS.CONVENTIONS_FAILED} />
      <Show
        when={conventionsAnswer()}
        fallback={
          <Show when={!conventionsRunning() && conventionsFailure() === null}>
            <p class={styles.note}>{t(I18N_KEYS.CONVENTIONS_BEFORE_FIRST)}</p>
          </Show>
        }
      >
        {(answer) => <Result project={props.project} answer={answer()} />}
      </Show>
    </>
  );
}

/** Takes the question of the address and keeps the address in step with it, so that going back,
 * reloading and sharing the link find the same view (ADR 0157). */
function keepAddress(from: ConventionsAddress): void {
  showTab(from.tab);
  setFindingFilter(from.filter);
  sortFindingsBy(from.sort);
  sortRulesBy(from.rulesSort);
  createEffect(() =>
    writeConventionsAddress({
      tab: shownTab(),
      filter: findingFilter(),
      sort: sortOfFindings(),
      rulesSort: sortOfRules(),
    }),
  );
}

/** The screen "Conventions": the convention check of the console for the project
 * folder (ADR 0116). */
export function ConventionsScreen() {
  keepAddress(readConventionsAddress());
  // Another project starts on the tab "Check", as the screen "Bridges" does.
  createEffect(on(activeProject, () => showTab(TAB.check), { defer: true }));
  return (
    <>
      <header>
        <h1>{t(I18N_KEYS.CONVENTIONS_TITLE)}</h1>
        <p class={styles.sub}>{t(I18N_KEYS.CONVENTIONS_SUBTITLE)}</p>
      </header>
      <Show
        when={activeProject()}
        fallback={<p class={styles.note}>{t(I18N_KEYS.CONVENTIONS_NO_PROJECT)}</p>}
      >
        {(project) => (
          <>
            <Tabs />
            <div role="tabpanel">
              <Show when={shownTab() === TAB.check} fallback={<RulesTable project={project()} />}>
                <CheckTab project={project()} />
              </Show>
            </div>
          </>
        )}
      </Show>
    </>
  );
}
