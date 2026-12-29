import { createEffect, createResource, createSignal, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { PrimaryButton } from "../../shared/ui/Button";
import { failed, type Failure } from "../explorer/failure";
import type { GroupInfo } from "../projects/groupConsts";
import { type Level, type LevelFiles, levelsOf, readLevels } from "./levels";
import { Problem } from "./Problem";
import { exportFile } from "./store";
import { CloseButton, TransferDialog } from "./TransferDialog";
import type { ExportableFile } from "./types";
import shell from "./Conflict.module.css";
import styles from "./Transfer.module.css";

/** The file the export of a level writes: the first name that is not blocked. */
function fileOf(found: LevelFiles): ExportableFile | undefined {
  return "files" in found ? found.files.export.find((one) => !one.blocked) : undefined;
}

/** Whether the level can be exported at all: it has a folder and a name that may be written. */
function exportable(found: LevelFiles): boolean {
  return "files" in found && found.files.folder && fileOf(found) !== undefined;
}

/** One row: the tick, the file and the level it belongs to, and what it holds. */
function Row(props: {
  found: LevelFiles;
  ticked: boolean;
  onToggle: () => void;
  first: (el: HTMLInputElement) => void;
  isFirst: boolean;
}) {
  const file = () => fileOf(props.found);
  return (
    <li>
      <label>
        <input
          type="checkbox"
          disabled={!exportable(props.found)}
          ref={(el) => props.isFirst && props.first(el)}
          checked={props.ticked}
          onChange={props.onToggle}
        />
        <span class={styles.name}>{file()?.file ?? ""}</span>
        <span class={styles.size}>{props.found.level.label}</span>
        <Show when={"files" in props.found && props.found.files.folder}>
          <span class={styles.size}>
            {t(I18N_KEYS.INSTR_LEVELS_DOCUMENTS, {
              count: "files" in props.found ? props.found.files.documents : 0,
            })}
          </span>
        </Show>
        <Show when={"files" in props.found && !props.found.files.folder}>
          <span class={styles.size}>{t(I18N_KEYS.INSTR_LEVELS_NO_FOLDER)}</span>
        </Show>
        <Show when={file()?.exists}>
          <span class={styles.size}>{t(I18N_KEYS.INSTR_LEVELS_EXISTS)}</span>
        </Show>
      </label>
      <Show when={"failure" in props.found && props.found.failure}>
        {(failure) => <Problem failure={failure()} />}
      </Show>
    </li>
  );
}

/** The levels that are ticked at first: those that can be written and have no file yet. A file
 * that exists is ticked only by the person, and that tick is the confirmation to replace it. */
function defaultTicked(rows: readonly LevelFiles[]): number[] {
  return rows
    .filter((row) => exportable(row) && !fileOf(row)?.exists)
    .map((row) => row.level.project);
}

/** A level that could not be written, with why. */
interface Refused {
  level: Level;
  file: string;
  failure: Failure;
}

/** Writes the ticked levels one after the other, each through the export of its own project. */
async function writeAll(rows: readonly LevelFiles[]) {
  const messages: string[] = [];
  const refused: Refused[] = [];
  for (const row of rows) {
    const file = fileOf(row);
    if (file === undefined) continue;
    try {
      const out = await exportFile(row.level.project, file.file, file.exists);
      messages.push(levelMessage(row.level, out.file, out.written));
    } catch (error) {
      refused.push({ level: row.level, file: file.file, failure: failed(error) });
    }
  }
  return { messages, refused };
}

function levelMessage(level: Level, file: string, written: boolean): string {
  return t(written ? I18N_KEYS.INSTR_LEVELS_DONE : I18N_KEYS.INSTR_LEVELS_KEPT, {
    level: level.label,
    file,
  });
}

/** What the dialog holds and does: the ticks and the writing level after level. */
function useLevelsExport(group: GroupInfo) {
  const [found] = createResource(() => levelsOf(group), readLevels);
  const [ticked, setTicked] = createSignal<readonly number[]>([]);
  const [messages, setMessages] = createSignal<readonly string[]>([]);
  const [refused, setRefused] = createSignal<readonly Refused[]>([]);
  const [busy, setBusy] = createSignal(false);
  createEffect(() => setTicked(defaultTicked(found() ?? [])));
  const flip = (project: number) =>
    setTicked((now) =>
      now.includes(project) ? now.filter((one) => one !== project) : [...now, project],
    );
  const chosen = () => (found() ?? []).filter((row) => ticked().includes(row.level.project));
  const run = async () => {
    setBusy(true);
    const out = await writeAll(chosen());
    setMessages(out.messages);
    setRefused(out.refused);
    setBusy(false);
  };
  return { found, ticked, flip, chosen, run, busy, messages, refused };
}

/** What the writing said: the files that were written and the levels that were refused. */
function Results(props: { messages: readonly string[]; refused: readonly Refused[] }) {
  return (
    <>
      <For each={props.messages}>
        {(message) => (
          <p class={styles.done} role="status">
            {message}
          </p>
        )}
      </For>
      <For each={props.refused}>
        {(one) => (
          <>
            <p class={styles.hint}>
              {t(I18N_KEYS.INSTR_LEVELS_FAILED, { level: one.level.label, path: one.file })}
            </p>
            <Problem failure={one.failure} />
          </>
        )}
      </For>
    </>
  );
}

/** The list of the levels with their ticks. */
function Rows(props: {
  state: ReturnType<typeof useLevelsExport>;
  first: (el: HTMLInputElement) => void;
}) {
  return (
    <ul class={styles.files}>
      <For each={props.state.found() ?? []}>
        {(row, index) => (
          <Row
            found={row}
            ticked={props.state.ticked().includes(row.level.project)}
            onToggle={() => props.state.flip(row.level.project)}
            first={props.first}
            isFirst={index() === 0}
          />
        )}
      </For>
    </ul>
  );
}

/** The dialog that exports the instructions of the main project and of every sub project, each
 * into the file of its own folder (mock 163). Every write is the export of one project, so the
 * rights, the folder, the file names and the overwrite rule are those of that project. */
export function LevelsExportDialog(props: { group: GroupInfo; onClose: () => void }) {
  const state = useLevelsExport(props.group);
  let first: HTMLElement | undefined;
  return (
    <TransferDialog
      title={t(I18N_KEYS.INSTR_LEVELS_EXPORT_TITLE)}
      onClose={props.onClose}
      first={() => first}
      actions={
        <>
          <CloseButton label={t(I18N_KEYS.INSTR_TRANSFER_CANCEL)} onClick={props.onClose} />
          <PrimaryButton
            disabled={state.busy() || state.chosen().length === 0}
            onClick={() => void state.run()}
          >
            {t(I18N_KEYS.INSTR_LEVELS_EXPORT_SUBMIT, { count: state.chosen().length })}
          </PrimaryButton>
        </>
      }
    >
      <p class={styles.lead}>{t(I18N_KEYS.INSTR_LEVELS_EXPORT_INTRO)}</p>
      <Rows state={state} first={(el) => (first = el)} />
      <p class={shell.note}>{t(I18N_KEYS.INSTR_LEVELS_EXPORT_NOTE)}</p>
      <Results messages={state.messages()} refused={state.refused()} />
    </TransferDialog>
  );
}
