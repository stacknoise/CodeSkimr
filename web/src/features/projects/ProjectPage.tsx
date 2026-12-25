import { createEffect, For, Match, on, Show, Switch } from "solid-js";
import { EXPLORER_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { layerOpenAtKey } from "../../shared/keys/layers";
import { openProject } from "../../shared/project/active";
import { cx } from "../../shared/ui/cx";
import { ErrorNote } from "../../shared/ui/ErrorDetails";
import { Icon } from "../../shared/ui/Icon";
import { Pill } from "../../shared/ui/Pill";
import { cancelScan } from "../scan/cancel";
import { cancelJob, runsElsewhere, stopAsked, stopFailed, stoppableJobOf } from "../scan/jobs";
import { elsewhereText } from "../scan/jobsView";
import { ScanTab, useCancelKey, useScanOf } from "../scan/ScanTab";
import { BareButton, Button, PrimaryButton } from "../../shared/ui/Button";
import { ARIA_ROLE } from "../../shared/ui/consts";
import {
  ADOPT_PHASE,
  IGNORED_REPO_FILE,
  AT_SIGN,
  PANEL_ID,
  TAB_ID,
  UNSAVED_MARK,
  TAB_IN,
  TAB_OUT,
  TAB_STEP,
  COMMIT_LENGTH,
  PART_SEPARATOR,
  PROJECT_TAB,
  PROJECT_TABS,
  SOURCE_KIND,
  type ProjectTab,
} from "./consts";
import { Level2Panel } from "./Level2Panel";
import { Level2Switch } from "./Level2Switch";
import { Overview } from "./Overview";
import { ProjectToolsPanel } from "../mcptools/ProjectToolsPanel";
import { GitHistoryTab } from "./GitHistoryTab";
import { projectTab, showTab } from "./page";
import { projectsScanning, renamingProject } from "./projects";
import { createAdopt, type AdoptState } from "./repoFile";
import { RemoveAction, removeQuestionOpen } from "./RemoveAction";
import { interruptedNow, removingNow } from "./removing";
import { RenameButton, RenameField } from "./RenameForm";
import { ScanPanel } from "./ScanPanel";
import { ScopePanel } from "./ScopePanel";
import { scopeDraftOf } from "./scopeDraft";
import { stateOf } from "./state";
import { ToolsPanel } from "./ToolsPanel";
import type { ProjectRow } from "./types";
import styles from "./ProjectPage.module.css";

/** Path or address, and for a Git project the branch and the short commit. */
export function sourceLine(row: ProjectRow): string {
  const kind = t(
    row.kind === SOURCE_KIND.git ? I18N_KEYS.PROJECTS_SOURCE_GIT : I18N_KEYS.PROJECTS_SOURCE_FOLDER,
  );
  const place = [row.branch, row.commit?.slice(0, COMMIT_LENGTH)]
    .filter((part): part is string => !!part)
    .join(AT_SIGN);
  return [kind, row.location, place].filter((part) => part !== "").join(PART_SEPARATOR);
}

/** The icons for rename and remove; a project that is being removed has none, one whose removal
 * was interrupted can only be removed again. */
function Icons(props: { row: ProjectRow; onRemove: (id: number) => Promise<boolean> }) {
  const remove = () => (
    <RemoveAction row={props.row} onRemove={() => props.onRemove(props.row.id)} />
  );
  return (
    <Switch>
      <Match when={interruptedNow(props.row)}>{remove()}</Match>
      <Match when={!removingNow(props.row) && !props.row.running}>
        <RenameButton id={props.row.id} name={props.row.name} />
        {remove()}
      </Match>
    </Switch>
  );
}

/** Why a scan of another program could not be stopped, with its code, until the next try. */
function StopFailure() {
  return (
    <Show when={stopFailed()}>
      {(failure) => <ErrorNote message={codeText(failure().code)} code={failure().code} />}
    </Show>
  );
}

/** The registered message of a code, or the general one when the server gave none. */
function codeText(code: ErrorCode | null): string {
  return code === null ? t(I18N_KEYS.SCAN_CANCEL_FAILED) : errorText(code);
}

/** "Cancel" of the running scan. A scan of this app ends with the key Esc; one of another program
 * (a console, its watch mode) is asked to stop through the job register (ADR 0120), except an
 * agent's, which has no way to stop and says so. */
export function CancelButton(props: { row: ProjectRow }) {
  const elsewhere = () => runsElsewhere(props.row.running_in);
  const stoppable = () => (elsewhere() ? stoppableJobOf(props.row.id) : null);
  const stuck = () => elsewhere() && stoppable() === null;
  const asked = () => {
    const job = stoppable();
    return job !== null && stopAsked(job.id);
  };
  const stop = () => {
    const job = stoppable();
    if (job) {
      void cancelJob(job.id);
    } else if (!elsewhere()) {
      void cancelScan(props.row.id);
    }
  };
  return (
    <>
      <Button
        disabled={stuck() || asked()}
        title={
          stuck()
            ? elsewhereText(I18N_KEYS.SCAN_EXTERNAL_CANCEL_HINT, props.row.running_in ?? "")
            : undefined
        }
        onClick={stop}
      >
        {asked() ? t(I18N_KEYS.SCAN_ACTION_CANCELLING) : t(I18N_KEYS.SCAN_ACTION_CANCEL)}
        {/* The key ends only a scan of this app, so a scan of another program shows none. */}
        <Show when={!elsewhere()}>
          {" "}
          <kbd class={styles.kbd}>{t(I18N_KEYS.SCAN_CANCEL_KEY)}</kbd>
        </Show>
      </Button>
      <StopFailure />
    </>
  );
}

/** While a scan runs "Cancel"; and "Open in explorer". Scanning again is done in the tab "Scan". */
function Actions(props: { row: ProjectRow; running: boolean }) {
  return (
    <>
      <Show when={!removingNow(props.row)}>
        <Show when={props.running}>
          <CancelButton row={props.row} />
        </Show>
        <PrimaryButton
          onClick={() => {
            openProject(props.row.id);
            navigate(EXPLORER_ROUTE.path);
          }}
        >
          {t(I18N_KEYS.PROJECTS_OPEN_EXPLORER)}
        </PrimaryButton>
      </Show>
    </>
  );
}

/** The head of the page: name (or the rename field), the one state, the source and the actions. */
function Head(props: {
  row: ProjectRow;
  running: boolean;
  onRemove: (id: number) => Promise<boolean>;
}) {
  const state = () => stateOf(props.row, projectsScanning().has(props.row.id));
  return (
    <header class={styles.head}>
      <div class={styles.title}>
        <div class={styles.nameRow}>
          <Show when={renamingProject()?.id !== props.row.id}>
            <h2 class={styles.name}>{props.row.name}</h2>
          </Show>
          <RenameField id={props.row.id} name={props.row.name} />
          <Pill tone={state().tone}>{state().text}</Pill>
        </div>
        <p class={styles.source}>{sourceLine(props.row)}</p>
      </div>
      <div class={styles.actions}>
        <Actions row={props.row} running={props.running} />
        <Icons row={props.row} onRemove={props.onRemove} />
      </div>
    </header>
  );
}

/** The note that a `.codeskimr.toml` of the repository of a Git project is ignored: layers, rules
 * and settings of the project come from its local project file (ADR 0255). */
/** The registered code of a failed take-over; none for a server that could not be reached. */
function failureOf(state: AdoptState): { code: ErrorCode } | undefined {
  const code = typeof state === "object" ? state.failure.code : null;
  return code === null ? undefined : { code };
}

/** The note stays while the repository file can be taken over and while the take-over and the scan
 * after it run; afterwards the overview tells that the file is local (it is not shown twice). */
function noticeShown(row: ProjectRow, state: AdoptState): boolean {
  const adopting = state === ADOPT_PHASE.running || state === ADOPT_PHASE.done;
  return (
    row.ignored_repo_file === IGNORED_REPO_FILE.adoptable ||
    (row.ignored_repo_file === IGNORED_REPO_FILE.localExists &&
      adopting &&
      projectsScanning().has(row.id))
  );
}

function RepoFileNotice(props: { row: ProjectRow }) {
  const adopt = createAdopt(() => props.row.id);
  const busy = () => adopt.state() === ADOPT_PHASE.running || projectsScanning().has(props.row.id);
  return (
    <Show when={noticeShown(props.row, adopt.state())}>
      <div class={styles.notice} role="status">
        <p class={styles.noticeTitle}>{t(I18N_KEYS.PROJECTS_REPO_FILE_IGNORED_TITLE)}</p>
        <p>{t(I18N_KEYS.PROJECTS_REPO_FILE_IGNORED_TEXT)}</p>
        <Show when={adopt.state() === ADOPT_PHASE.done}>
          <p>{t(I18N_KEYS.PROJECTS_REPO_FILE_ADOPTED)}</p>
        </Show>
        <Show when={failureOf(adopt.state())}>
          {(failure) => <ErrorNote message={errorText(failure().code)} code={failure().code} />}
        </Show>
        <Show when={props.row.ignored_repo_file === IGNORED_REPO_FILE.adoptable}>
          <div>
            <Button disabled={busy()} onClick={() => void adopt.run()}>
              {t(I18N_KEYS.PROJECTS_REPO_FILE_ADOPT)}
            </Button>
          </div>
        </Show>
      </div>
    </Show>
  );
}

/** The mark after the name of the tab "Scope" while a choice on it is not saved. */
function UnsavedMark(props: { show: boolean }) {
  return (
    <Show when={props.show}>
      <span
        title={t(I18N_KEYS.PROJECTS_TAB_SCOPE_UNSAVED)}
        aria-label={t(I18N_KEYS.PROJECTS_TAB_SCOPE_UNSAVED)}
      >
        {UNSAVED_MARK}
      </span>
    </Show>
  );
}

/** The tabs: `tablist` with the arrow keys moving between them. */
function Tabs(props: { project: number }) {
  const unsaved = () => scopeDraftOf(props.project) !== undefined;
  const move = (event: KeyboardEvent, index: number) => {
    const step = TAB_STEP[event.key] ?? 0;
    const next = PROJECT_TABS[(index + step + PROJECT_TABS.length) % PROJECT_TABS.length];
    if (step !== 0 && next !== undefined) {
      event.preventDefault();
      event.stopPropagation();
      showTab(next.id);
      queueMicrotask(() => document.getElementById(`${TAB_ID}${next.id}`)?.focus());
    }
  };
  return (
    <div class={styles.tabs} role="tablist" aria-label={t(I18N_KEYS.PROJECTS_TABS_LABEL)}>
      <For each={PROJECT_TABS}>
        {(tab, index) => (
          <BareButton
            role={ARIA_ROLE.tab}
            id={`${TAB_ID}${tab.id}`}
            aria-controls={`${PANEL_ID}${tab.id}`}
            aria-selected={projectTab() === tab.id}
            tabindex={projectTab() === tab.id ? TAB_IN : TAB_OUT}
            class={cx(styles.tab, projectTab() === tab.id && styles.on)}
            onClick={() => showTab(tab.id)}
            onKeyDown={(event) => move(event, index())}
          >
            {t(tab.label)}
            <UnsavedMark show={tab.id === PROJECT_TAB.scope && unsaved()} />
          </BareButton>
        )}
      </For>
    </div>
  );
}

/** The content of the shown tab. */
function Panel(props: { row: ProjectRow; tab: ProjectTab }) {
  return (
    <div role="tabpanel" id={`${PANEL_ID}${props.tab}`} aria-labelledby={`${TAB_ID}${props.tab}`}>
      <Switch>
        <Match when={props.tab === PROJECT_TAB.overview}>
          <Overview row={props.row} />
        </Match>
        <Match when={props.tab === PROJECT_TAB.scan}>
          <ScanTab row={props.row} />
        </Match>
        <Match when={props.tab === PROJECT_TAB.scope}>
          <ScopePanel row={props.row} />
        </Match>
        <Match when={props.tab === PROJECT_TAB.level2}>
          <div class={styles.stack}>
            <Level2Switch row={props.row} />
            <Level2Panel row={props.row} />
            <ScanPanel row={props.row} />
          </div>
        </Match>
        <Match when={props.tab === PROJECT_TAB.tools}>
          <ToolsPanel row={props.row} />
        </Match>
        <Match when={props.tab === PROJECT_TAB.git}>
          <GitHistoryTab row={props.row} />
        </Match>
        <Match when={props.tab === PROJECT_TAB.mcp}>
          <ProjectToolsPanel project={props.row.id} name={props.row.name} />
        </Match>
      </Switch>
    </div>
  );
}

/** The page of the selected project (mock 23): head, tabs and the content of the tab. The key
 * Esc cancels a scan only when no input or question is open. */
export function ProjectPage(props: {
  row: ProjectRow;
  onRemove: (id: number) => Promise<boolean>;
}) {
  const { running } = useScanOf(() => props.row);
  // Esc ends only a scan of this app; one of another program is ended there (ADR 0120).
  useCancelKey(
    () => props.row.id,
    () => running() && !runsElsewhere(props.row.running_in),
    () => renamingProject() === null && !removeQuestionOpen() && !layerOpenAtKey(),
  );
  // A scan that starts brings the page to its tab; the tab stays free afterwards.
  createEffect(
    on(running, (now, was) => {
      if (now && !was) {
        showTab(PROJECT_TAB.scan);
      }
    }),
  );
  return (
    <section class={styles.page} aria-label={props.row.name}>
      <Head row={props.row} running={running()} onRemove={props.onRemove} />
      <RepoFileNotice row={props.row} />
      <div class={styles.card}>
        <Tabs project={props.row.id} />
        <div class={styles.body}>
          <Panel row={props.row} tab={projectTab()} />
        </div>
      </div>
    </section>
  );
}
