import { createEffect, createResource, createSignal, For, Show } from "solid-js";
import { LEVEL_ROOT } from "./consts";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import type { Failure } from "../explorer/failure";
import type { GroupInfo } from "../projects/groupConsts";
import { PATH_PART_SEPARATOR } from "./consts";
import { insideSub, type Level, type LevelFiles, levelsOf, readLevels } from "./levels";
import { Problem } from "./Problem";
import { importFile } from "./store";
import { LevelsDialog, submitOf } from "./LevelsDialog";
import shell from "./Conflict.module.css";
import styles from "./Transfer.module.css";

/** One file that the import offers, at the level whose folder it lies in. */
interface Candidate {
  level: Level;
  path: string;
  bytes: number;
  imported: boolean;
  /** The file has the name that an export writes. */
  usual: boolean;
}

/** The key of a candidate: the level and the path below the folder of that level. */
function keyOf(one: Pick<Candidate, "level" | "path">): string {
  return `${one.level.project}:${one.path}`;
}

/** The candidates of all levels. A file of the main folder that lies inside a sub folder is left
 * out there: the listing of that sub project has it, relative to its own folder. */
export function candidatesOf(rows: readonly LevelFiles[]): Candidate[] {
  const subs = rows.map((row) => row.level.subPath);
  return rows.flatMap((row) => {
    if (row.files === null || !row.files.folder) return [];
    const usual = row.files.export.map((one) => one.file);
    return row.files.import
      .filter((file) => row.level.subPath !== null || !insideSub(file.path, subs))
      .map((file) => ({
        level: row.level,
        path: file.path,
        bytes: file.bytes,
        imported: file.imported,
        usual: usual.includes(file.path.split(PATH_PART_SEPARATOR).pop() ?? ""),
      }));
  });
}

/** A file that was refused, with why. */
interface Refused {
  one: Candidate;
  failure: Failure;
}

/** Imports the chosen files, each through the import of its own level. */
async function importAll(chosen: readonly Candidate[]): Promise<Refused[]> {
  const refused: Refused[] = [];
  for (const one of chosen) {
    const failure = await importFile(one.level.project, one.path);
    if (failure !== null) refused.push({ one, failure });
  }
  return refused;
}

/** What the dialog holds and does. */
function useLevelsImport(group: GroupInfo, onDone: () => void) {
  const [found] = createResource(() => levelsOf(group), readLevels);
  const candidates = () => candidatesOf(found() ?? []);
  const [ticked, setTicked] = createSignal<readonly string[]>([]);
  const [refused, setRefused] = createSignal<readonly Refused[]>([]);
  const [busy, setBusy] = createSignal(false);
  createEffect(() =>
    setTicked(
      candidates()
        .filter((one) => one.usual && !one.imported)
        .map(keyOf),
    ),
  );
  const flip = (key: string) =>
    setTicked((now) => (now.includes(key) ? now.filter((one) => one !== key) : [...now, key]));
  const chosen = () => candidates().filter((one) => ticked().includes(keyOf(one)));
  const run = async () => {
    setBusy(true);
    const failed = await importAll(chosen());
    setBusy(false);
    setRefused(failed);
    if (failed.length === 0) onDone();
  };
  return { found, candidates, ticked, flip, chosen, run, busy, refused };
}

/** What a row says about its file: the path, the level and its folder, the size, and whether it
 * was imported before. */
function Facts(props: { one: Candidate }) {
  return (
    <>
      <span class={styles.name}>{props.one.path}</span>
      <span class={styles.size}>{props.one.level.label}</span>
      <span class={styles.size}>{props.one.level.subPath ?? LEVEL_ROOT}</span>
      <span class={styles.size}>{t(I18N_KEYS.INSTR_IMPORT_SIZE, { bytes: props.one.bytes })}</span>
      <Show when={props.one.imported}>
        <span class={styles.size}>{t(I18N_KEYS.INSTR_IMPORT_ALREADY)}</span>
      </Show>
    </>
  );
}

/** The list of the files, one row each with the tick, the path and the level. */
function Candidates(props: {
  items: readonly Candidate[];
  ticked: readonly string[];
  onToggle: (key: string) => void;
}) {
  return (
    <Show
      when={props.items.length > 0}
      fallback={<p class={styles.hint}>{t(I18N_KEYS.INSTR_LEVELS_IMPORT_NONE)}</p>}
    >
      <ul class={styles.files}>
        <For each={props.items}>
          {(one) => (
            <li>
              <label>
                <input
                  type="checkbox"
                  checked={props.ticked.includes(keyOf(one))}
                  aria-label={one.path}
                  onChange={() => props.onToggle(keyOf(one))}
                />
                <Facts one={one} />
              </label>
            </li>
          )}
        </For>
      </ul>
    </Show>
  );
}

/** The files that were refused, with why. */
function Results(props: { refused: readonly Refused[] }) {
  return (
    <For each={props.refused}>
      {(one) => (
        <>
          <p class={styles.hint}>
            {t(I18N_KEYS.INSTR_LEVELS_FAILED, { level: one.one.level.label, path: one.one.path })}
          </p>
          <Problem failure={one.failure} />
        </>
      )}
    </For>
  );
}

/** The dialog that imports the files of the main folder and of every sub folder, each into the
 * level whose folder it lies in (mock 163). Every import is the import of one project, with a path
 * from that project's own listing: nothing here builds a path. An import only makes proposals. */
export function LevelsImportDialog(props: {
  group: GroupInfo;
  onClose: () => void;
  onDone: () => void;
}) {
  const state = useLevelsImport(props.group, props.onDone);
  return (
    <LevelsDialog
      title={t(I18N_KEYS.INSTR_LEVELS_IMPORT_TITLE)}
      onClose={props.onClose}
      submit={submitOf(
        t(I18N_KEYS.INSTR_LEVELS_IMPORT_SUBMIT, { count: state.chosen().length }),
        state,
      )}
    >
      <p class={styles.lead}>{t(I18N_KEYS.INSTR_LEVELS_IMPORT_INTRO)}</p>
      <Candidates items={state.candidates()} ticked={state.ticked()} onToggle={state.flip} />
      <p class={shell.note}>{t(I18N_KEYS.INSTR_IMPORT_PROPOSAL)}</p>
      <Results refused={state.refused()} />
    </LevelsDialog>
  );
}
