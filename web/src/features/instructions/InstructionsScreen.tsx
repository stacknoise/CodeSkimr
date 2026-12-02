import { createEffect, createSignal, on, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { clearJump, jumpMissing } from "../change/jump";
import { VIEW } from "./consts";
import { Detail } from "./Detail";
import { Editor } from "./Editor";
import { Filters } from "./Filters";
import { passes } from "./filter";
import { AgentWrite } from "./AgentWrite";
import { Origin } from "./Origin";
import { Problem } from "./Problem";
import {
  chooseInstruction,
  clearChoice,
  currentView,
  detailError,
  detailOf,
  isCreating,
  selectedId,
  startCreating,
} from "./state";
import {
  instructions,
  instructionsFailure,
  instructionsLoaded,
  loadAgentWrite,
  loadInstructions,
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

/** The buttons at the top right: the export (it comes with a later step, so it is off and says so)
 * and "New section". */
function HeadActions() {
  return (
    <div class={styles.actions}>
      <button
        type="button"
        class={styles.secondary}
        disabled
        title={t(I18N_KEYS.INSTR_EXPORT_HINT)}
      >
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

/** The page of reading: header, setting, and the list or the note that there is nothing yet. */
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
      <AgentWrite project={props.project} />
      <Show when={instructionsFailure()}>{(failed) => <Problem failure={failed()} />}</Show>
      <Show
        when={instructionsLoaded() && instructions().length === 0 && instructionsFailure() === null}
        fallback={<ListAndDetail project={props.project} />}
      >
        <p class={styles.note}>{t(I18N_KEYS.INSTR_EMPTY)}</p>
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
        void loadAgentWrite(project);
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
            <Editor project={project()} base={isCreating() ? null : detailOf()} />
          </Show>
          <Show when={currentView() === VIEW.origin ? detailOf() : null}>
            {(row) => <Origin row={row()} />}
          </Show>
        </>
      )}
    </Show>
  );
}
