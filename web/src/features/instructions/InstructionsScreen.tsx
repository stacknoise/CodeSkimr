import { createEffect, createSignal, on, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { clearJump, jumpMissing } from "../change/jump";
import { TabBar, type TabItem } from "../../shared/ui/TabBar";
import { DIALOG, PAGE, PAGE_TAB_PREFIX, STATUS, VIEW, type Dialog, type Page } from "./consts";
import { Detail } from "./Detail";
import { Editor } from "./Editor";
import { ExportDialog } from "./ExportDialog";
import { ImportDialog } from "./ImportDialog";
import { Filters } from "./Filters";
import { passes } from "./filter";
import { AgentWrite } from "./AgentWrite";
import { Origin } from "./Origin";
import { ReviewTab } from "./ReviewTab";
import { Problem } from "./Problem";
import {
  applyRequest,
  chooseInstruction,
  clearChoice,
  currentPage,
  currentView,
  editedInstruction,
  detailError,
  detailOf,
  isCreating,
  selectedId,
  showPage,
  startCreating,
} from "./state";
import {
  instructions,
  instructionsFailure,
  instructionsLoaded,
  loadAgentWrite,
  loadInstructions,
  loadReviews,
  NO_FILTER,
} from "./store";
import { InstructionTable } from "./Table";
import type { Instruction, InstructionFilter } from "./types";
import styles from "./Instructions.module.css";

const [filter, setFilter] = createSignal<InstructionFilter>(NO_FILTER);

/** Forgets the filter (the tests of the screen). */
export function resetInstructionsFilter(): void {
  setFilter(NO_FILTER);
}

const [openDialog, setOpenDialog] = createSignal<Dialog | null>(null);

/** The buttons at the top right: the import of files, the export into a file and "New section". */
function HeadActions() {
  return (
    <div class={styles.actions}>
      <button type="button" class={styles.secondary} onClick={() => setOpenDialog(DIALOG.import)}>
        {t(I18N_KEYS.INSTR_IMPORT)}
      </button>
      <button type="button" class={styles.secondary} onClick={() => setOpenDialog(DIALOG.export)}>
        {t(I18N_KEYS.INSTR_EXPORT)}
      </button>
      <button type="button" class={styles.primary} onClick={startCreating}>
        {t(I18N_KEYS.INSTR_NEW)}
      </button>
    </div>
  );
}

/** The note that the newest scan does not know the name of the last jump. */
function GoneNote() {
  return (
    <Show when={jumpMissing()}>
      <p class={styles.goneNote} role="status">
        <button
          type="button"
          class={styles.gone}
          title={t(I18N_KEYS.INSTR_SYMBOL_GONE_HIDE)}
          onClick={clearJump}
        >
          {t(I18N_KEYS.INSTR_SYMBOL_GONE)}
        </button>
      </p>
    </Show>
  );
}

/** The table and the chosen instruction side by side. */
function Split(props: { project: number; rows: readonly Instruction[] }) {
  return (
    <div class={styles.split}>
      <Show
        when={props.rows.length > 0}
        fallback={<p class={styles.note}>{t(I18N_KEYS.INSTR_NONE_MATCH)}</p>}
      >
        <InstructionTable
          rows={props.rows}
          chosen={selectedId()}
          onChoose={(id) => void chooseInstruction(props.project, id)}
        />
      </Show>
      <Show when={detailOf()}>{(row) => <Detail project={props.project} row={row()} />}</Show>
      <Show when={detailError()}>{(failed) => <Problem failure={failed()} />}</Show>
    </div>
  );
}

/** The list on the left and the chosen instruction on the right (mock 56 a). */
function ListAndDetail(props: { project: number }) {
  const shown = () => instructions().filter((row) => passes(row, filter()));
  return (
    <>
      <Filters filter={filter()} onChange={setFilter} />
      <p class={styles.note}>
        {t(I18N_KEYS.INSTR_SHOWN, { shown: shown().length, total: instructions().length })}
      </p>
      <GoneNote />
      <Split project={props.project} rows={shown()} />
    </>
  );
}

/** How many things wait for a person: proposals for changes and new documents that are proposals. */
function waitingCount(): number {
  return instructions().reduce(
    (sum, row) => sum + row.proposals + (row.status === STATUS.proposed ? 1 : 0),
    0,
  );
}

/** The two pages of the screen: all instructions, and the proposals that wait with their number.
 * Choosing a page reads both lists again, because agents write while the screen is open. */
function Pages(props: { project: number }) {
  const tabs = (): TabItem<Page>[] => [
    { id: PAGE.all, label: t(I18N_KEYS.INSTR_PAGE_ALL) },
    { id: PAGE.review, label: t(I18N_KEYS.INSTR_PAGE_REVIEW), count: waitingCount() },
  ];
  return (
    <TabBar
      tabs={tabs()}
      current={currentPage()}
      idPrefix={PAGE_TAB_PREFIX}
      label={t(I18N_KEYS.INSTR_PAGES_LABEL)}
      onSelect={(next) => {
        showPage(next);
        void Promise.all([loadInstructions(props.project), loadReviews(props.project)]);
      }}
    />
  );
}

/** After an import the proposals wait on their page: show it and read both lists again. */
function importDone(project: number): void {
  setOpenDialog(null);
  showPage(PAGE.review);
  void Promise.all([loadInstructions(project), loadReviews(project)]);
}

/** The dialog of the import or the export, if one is open. */
function Dialogs(props: { project: number }) {
  return (
    <>
      <Show when={openDialog() === DIALOG.import}>
        <ImportDialog
          project={props.project}
          onClose={() => setOpenDialog(null)}
          onDone={() => importDone(props.project)}
        />
      </Show>
      <Show when={openDialog() === DIALOG.export}>
        <ExportDialog project={props.project} onClose={() => setOpenDialog(null)} />
      </Show>
    </>
  );
}

/** The page of reading: header, setting, the two pages, and the list or the note that there is
 * nothing yet. */
function ReadingPage(props: { project: number }) {
  return (
    <>
      <header class={styles.pageHead}>
        <div>
          <h1>{t(I18N_KEYS.INSTR_TITLE)}</h1>
          <p class={styles.sub}>{t(I18N_KEYS.INSTR_SUBTITLE)}</p>
        </div>
        <HeadActions />
      </header>
      <Dialogs project={props.project} />
      <AgentWrite project={props.project} />
      <Show when={instructionsFailure()}>{(failed) => <Problem failure={failed()} />}</Show>
      <Pages project={props.project} />
      <Show when={currentPage() === PAGE.review}>
        <ReviewTab project={props.project} />
      </Show>
      <Show when={currentPage() === PAGE.all}>
        <Show
          when={
            instructionsLoaded() && instructions().length === 0 && instructionsFailure() === null
          }
          fallback={<ListAndDetail project={props.project} />}
        >
          <p class={styles.note}>{t(I18N_KEYS.INSTR_EMPTY)}</p>
        </Show>
      </Show>
    </>
  );
}

/** The screen "Instructions" of the open project (ADR 0153): the list with origin and status,
 * reading, editing, the origin and the conflict dialog. Writing and deleting are commands of the UI
 * that the server only runs for the page itself. */
export function InstructionsScreen() {
  createEffect(
    on(activeProject, (project) => {
      clearChoice();
      if (project !== null) {
        void loadInstructions(project);
        void loadReviews(project);
        void loadAgentWrite(project);
        void applyRequest(project);
      }
    }),
  );
  return (
    <Show when={activeProject()}>
      {(project) => (
        <>
          <Show when={currentView() === VIEW.read}>
            <ReadingPage project={project()} />
          </Show>
          <Show when={currentView() === VIEW.edit}>
            <Editor
              project={project()}
              base={isCreating() ? null : (editedInstruction() ?? detailOf())}
            />
          </Show>
          <Show when={currentView() === VIEW.origin ? detailOf() : null}>
            {(row) => <Origin row={row()} />}
          </Show>
        </>
      )}
    </Show>
  );
}
