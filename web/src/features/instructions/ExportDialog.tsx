import { createResource, createSignal, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { failed, type Failure } from "../explorer/failure";
import { LevelNote } from "./LevelNote";
import { Problem } from "./Problem";
import { exportFile, readFiles } from "./store";
import { CloseButton, NoFolder, TransferDialog } from "./TransferDialog";
import type { ExportableFile, ExportOut, FilesOut } from "./types";
import shell from "./Conflict.module.css";
import { PrimaryButton } from "../../shared/ui/Button";
import styles from "./Transfer.module.css";

/** The choice of the file; a file that exists says so, because the export replaces it. */
function Choice(props: {
  files: readonly ExportableFile[];
  chosen: string;
  onChoose: (file: string) => void;
  first: (el: HTMLInputElement) => void;
}) {
  return (
    <fieldset class={styles.files}>
      <legend class={styles.hint}>{t(I18N_KEYS.INSTR_EXPORT_FILE)}</legend>
      <ul class={styles.list}>
        <For each={props.files}>
          {(one, index) => (
            <li>
              <label title={one.blocked ? t(I18N_KEYS.INSTR_EXPORT_BLOCKED_HINT) : undefined}>
                <input
                  type="radio"
                  disabled={one.blocked}
                  name="instructions-export-file"
                  ref={(el) => index() === 0 && props.first(el)}
                  checked={props.chosen === one.file}
                  onChange={() => props.onChoose(one.file)}
                />
                <span class={styles.name}>{one.file}</span>
                <Show when={one.blocked}>
                  <span class={styles.size}>{t(I18N_KEYS.INSTR_EXPORT_BLOCKED)}</span>
                </Show>
                <Show when={one.exists}>
                  <span class={styles.size}>{t(I18N_KEYS.INSTR_EXPORT_EXISTS)}</span>
                </Show>
              </label>
            </li>
          )}
        </For>
      </ul>
    </fieldset>
  );
}

/** What the person must know before text goes into a file that other tools read as instructions.
 * Texts that no person approved (`approved_by` is empty: an agent text that "directly" let pass, or
 * a text stored before the field existed) still go into the file, so the dialog says how many
 * there are, whatever the setting is now. */
function Warnings(props: { files: FilesOut }) {
  return (
    <>
      <p class={styles.lead}>{t(I18N_KEYS.INSTR_EXPORT_INTRO, { count: props.files.documents })}</p>
      <p class={shell.note}>{t(I18N_KEYS.INSTR_EXPORT_WARNING)}</p>
      <Show when={props.files.unreviewed_documents > 0}>
        <p class={shell.note} role="alert">
          {t(I18N_KEYS.INSTR_EXPORT_UNREVIEWED, { count: props.files.unreviewed_documents })}
        </p>
      </Show>
    </>
  );
}

/** The result of an export, said in words. */
function Result(props: { out: ExportOut }) {
  return (
    <p class={styles.done} role="status">
      {t(props.out.written ? I18N_KEYS.INSTR_EXPORT_DONE : I18N_KEYS.INSTR_EXPORT_KEPT, {
        file: props.out.file,
        count: props.out.documents,
        bytes: props.out.bytes,
      })}
    </p>
  );
}

/** What the dialog of the export holds and does. */
function useExport(project: number) {
  const [files] = createResource(() => project, readFiles);
  const [chosen, setChosen] = createSignal<string | null>(null);
  const [replace, setReplace] = createSignal(false);
  const [busy, setBusy] = createSignal(false);
  const [problem, setProblem] = createSignal<Failure | null>(null);
  const [result, setResult] = createSignal<ExportOut | null>(null);
  const file = () => chosen() ?? files()?.export.find((one) => !one.blocked)?.file ?? "";
  const exists = () => files()?.export.find((one) => one.file === file())?.exists ?? false;
  const empty = () => (files()?.documents ?? 0) === 0;
  const ready = () => !busy() && file() !== "" && !empty() && (!exists() || replace());
  const choose = (next: string) => {
    setChosen(next);
    setReplace(false);
  };
  const run = async () => {
    setBusy(true);
    setProblem(null);
    try {
      setResult(await exportFile(project, file(), exists() && replace()));
    } catch (error) {
      setProblem(failed(error));
    }
    setBusy(false);
  };
  return { files, file, exists, empty, ready, replace, setReplace, choose, run, problem, result };
}

/** The choice of the file and the confirmation that a file that exists is replaced. */
function Target(props: { state: ReturnType<typeof useExport>; first: (el: HTMLElement) => void }) {
  const state = () => props.state;
  return (
    <Show when={state().files()}>
      {(found) => (
        <Show when={found().folder} fallback={<NoFolder />}>
          <LevelNote />
          <Choice
            files={found().export}
            chosen={state().file()}
            onChoose={state().choose}
            first={props.first}
          />
          <Show when={state().exists()}>
            <label class={styles.confirm}>
              <input
                type="checkbox"
                checked={state().replace()}
                onChange={(event) => state().setReplace(event.currentTarget.checked)}
              />
              {t(I18N_KEYS.INSTR_EXPORT_REPLACE, { file: state().file() })}
            </label>
          </Show>
        </Show>
      )}
    </Show>
  );
}

/** The dialog that writes the approved instructions into `CLAUDE.md` or `AGENTS.md` of the
 * project folder. A file that exists is replaced only after the person said so. */
export function ExportDialog(props: { project: number; onClose: () => void }) {
  const state = useExport(props.project);
  let first: HTMLElement | undefined;
  return (
    <TransferDialog
      title={t(I18N_KEYS.INSTR_EXPORT_TITLE)}
      onClose={props.onClose}
      first={() => first}
      actions={
        <>
          <CloseButton label={t(I18N_KEYS.INSTR_TRANSFER_CANCEL)} onClick={props.onClose} />
          <PrimaryButton
            disabled={!state.ready()}
            title={
              state.empty() && state.files() ? t(I18N_KEYS.INSTR_EXPORT_EMPTY_HINT) : undefined
            }
            onClick={() => void state.run()}
          >
            {t(I18N_KEYS.INSTR_EXPORT_SUBMIT)}
          </PrimaryButton>
        </>
      }
    >
      <Show when={state.files()}>{(found) => <Warnings files={found()} />}</Show>
      <Target state={state} first={(el) => (first = el)} />
      <Show when={state.files.error}>
        <Problem failure={failed(state.files.error)} />
      </Show>
      <Show when={state.problem()}>{(failure) => <Problem failure={failure()} />}</Show>
      <Show when={state.result()}>{(out) => <Result out={out()} />}</Show>
    </TransferDialog>
  );
}
