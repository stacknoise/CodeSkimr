import { createEffect, createResource, createSignal, For, Show } from "solid-js";
import { LEVEL_ROOT } from "./consts";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { failed, type Failure } from "../explorer/failure";
import type { GroupInfo } from "../projects/groupConsts";
import { type Level, type LevelFiles, levelsOf, readLevels } from "./levels";
import { Problem } from "./Problem";
import { exportFile } from "./store";
import { LevelsDialog, submitOf } from "./LevelsDialog";
import type { ExportableFile } from "./types";
import shell from "./Conflict.module.css";
import styles from "./Transfer.module.css";

/** The file the export of a level writes: the first name that is not blocked. */
function fileOf(found: LevelFiles): ExportableFile | undefined {
  return found.files?.export.find((one) => !one.blocked);
}

/** Whether the level can be exported at all: it has a folder and a name that may be written. */
function exportable(found: LevelFiles): boolean {
  return found.files?.folder === true && fileOf(found) !== undefined;
}

/** What a row says besides the file: the count, a missing folder, an existing file. */
function Notes(props: { found: LevelFiles }) {
  const files = () => props.found.files ?? undefined;
  return (
    <>
      <Show when={files()?.folder}>
        <span class={styles.size}>
          {t(I18N_KEYS.INSTR_LEVELS_DOCUMENTS, { count: files()?.documents ?? 0 })}
        </span>
      </Show>
      <Show when={files() !== undefined && !files()?.folder}>
        <span class={styles.size}>{t(I18N_KEYS.INSTR_LEVELS_NO_FOLDER)}</span>
      </Show>
      <Show when={fileOf(props.found)?.exists}>
        <span class={styles.size}>{t(I18N_KEYS.INSTR_LEVELS_EXISTS)}</span>
      </Show>
    </>
  );
}

/** One row: the tick, the file, the level and its folder, and what it holds. */
function Row(props: { found: LevelFiles; ticked: boolean; onToggle: () => void }) {
  return (
    <li>
      <label>
        <input
          type="checkbox"
          disabled={!exportable(props.found)}
          checked={props.ticked}
          onChange={props.onToggle}
        />
        <span class={styles.name}>{fileOf(props.found)?.file ?? ""}</span>
        <span class={styles.size}>{props.found.level.label}</span>
        <span class={styles.size}>{props.found.level.subPath ?? LEVEL_ROOT}</span>
        <Notes found={props.found} />
      </label>
      <Show when={props.found.failure}>{(failure) => <Problem failure={failure()} />}</Show>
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
function Rows(props: { state: ReturnType<typeof useLevelsExport> }) {
  return (
    <ul class={styles.files}>
      <For each={props.state.found() ?? []}>
        {(row) => (
          <Row
            found={row}
            ticked={props.state.ticked().includes(row.level.project)}
            onToggle={() => props.state.flip(row.level.project)}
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
  return (
    <LevelsDialog
      title={t(I18N_KEYS.INSTR_LEVELS_EXPORT_TITLE)}
      onClose={props.onClose}
      submit={submitOf(
        t(I18N_KEYS.INSTR_LEVELS_EXPORT_SUBMIT, { count: state.chosen().length }),
        state,
      )}
    >
      <p class={styles.lead}>{t(I18N_KEYS.INSTR_LEVELS_EXPORT_INTRO)}</p>
      <Rows state={state} />
      <p class={shell.note}>{t(I18N_KEYS.INSTR_LEVELS_EXPORT_NOTE)}</p>
      <Results messages={state.messages()} refused={state.refused()} />
    </LevelsDialog>
  );
}
