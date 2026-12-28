import { createResource, createSignal, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { failed, type Failure } from "../explorer/failure";
import { PrimaryButton } from "../../shared/ui/Button";
import { LevelNote } from "./LevelNote";
import { Problem } from "./Problem";
import { importFile, readFiles } from "./store";
import { CloseButton, NoFolder, TransferDialog } from "./TransferDialog";
import type { FilesOut } from "./types";
import shell from "./Conflict.module.css";
import styles from "./Transfer.module.css";
import { TextInput } from "../../shared/ui/TextInput";

/** The files that the dialog offers, each with a checkbox. */
function Candidates(props: {
  files: FilesOut;
  chosen: readonly string[];
  onToggle: (path: string) => void;
  first: (el: HTMLInputElement) => void;
}) {
  return (
    <Show
      when={props.files.import.length > 0}
      fallback={<p class={styles.hint}>{t(I18N_KEYS.INSTR_IMPORT_NONE)}</p>}
    >
      <ul class={styles.files}>
        <For each={props.files.import}>
          {(file, index) => (
            <li>
              <label>
                <input
                  type="checkbox"
                  ref={(el) => index() === 0 && props.first(el)}
                  checked={props.chosen.includes(file.path)}
                  onChange={() => props.onToggle(file.path)}
                />
                <span class={styles.name}>{file.path}</span>
                <span class={styles.size}>
                  {t(I18N_KEYS.INSTR_IMPORT_SIZE, { bytes: file.bytes })}
                </span>
              </label>
              <Show when={file.imported}>
                <span class={styles.size}>{t(I18N_KEYS.INSTR_IMPORT_ALREADY)}</span>
              </Show>
            </li>
          )}
        </For>
      </ul>
    </Show>
  );
}

/** The field for a path that is not in the list. */
function OtherFile(props: { value: string; onInput: (value: string) => void }) {
  return (
    <label class={styles.field}>
      <span>{t(I18N_KEYS.INSTR_IMPORT_OTHER)}</span>
      <TextInput
        type="text"
        value={props.value}
        placeholder={t(I18N_KEYS.INSTR_IMPORT_OTHER_PLACEHOLDER)}
        onInput={(event) => props.onInput(event.currentTarget.value)}
      />
    </label>
  );
}

/** A file that was refused, with why. */
interface Refused {
  path: string;
  failure: Failure;
}

/** Imports the paths one after the other; the paths that failed are returned with the failure. */
async function importAll(project: number, paths: readonly string[]) {
  const failures: Refused[] = [];
  for (const path of paths) {
    const failure = await importFile(project, path);
    if (failure !== null) {
      failures.push({ path, failure });
    }
  }
  return failures;
}

/** What the dialog of the import holds and does. */
function useImport(props: { project: number; onDone: () => void }) {
  const [files] = createResource(() => props.project, readFiles);
  const [chosen, setChosen] = createSignal<readonly string[]>([]);
  const [other, setOther] = createSignal("");
  const [busy, setBusy] = createSignal(false);
  const [failures, setFailures] = createSignal<readonly Refused[]>([]);
  const wanted = () => [...chosen(), ...(other().trim() === "" ? [] : [other().trim()])];
  const toggle = (path: string) =>
    setChosen((now) => (now.includes(path) ? now.filter((one) => one !== path) : [...now, path]));
  const run = async () => {
    setBusy(true);
    const failed = await importAll(props.project, wanted());
    setBusy(false);
    setFailures(failed);
    if (failed.length === 0) {
      props.onDone();
    }
  };
  return { files, chosen, other, setOther, busy, failures, wanted, toggle, run };
}

/** The content of the dialog: what the files are, the list, the other path and the notes. */
function ImportBody(props: {
  state: ReturnType<typeof useImport>;
  first: (el: HTMLElement) => void;
}) {
  const state = () => props.state;
  return (
    <>
      <p class={styles.lead}>{t(I18N_KEYS.INSTR_IMPORT_INTRO)}</p>
      <Show when={state().files()}>
        {(found) => (
          <Show when={found().folder} fallback={<NoFolder />}>
            <LevelNote />
            <Candidates
              files={found()}
              chosen={state().chosen()}
              onToggle={state().toggle}
              first={props.first}
            />
            <OtherFile value={state().other()} onInput={state().setOther} />
          </Show>
        )}
      </Show>
      <Show when={state().files.error}>
        <Problem failure={failed(state().files.error)} />
      </Show>
      <p class={shell.note}>{t(I18N_KEYS.INSTR_IMPORT_PROPOSAL)}</p>
      <For each={state().failures()}>
        {(one) => (
          <>
            <p class={styles.hint}>{t(I18N_KEYS.INSTR_IMPORT_FAILED, { path: one.path })}</p>
            <Problem failure={one.failure} />
          </>
        )}
      </For>
    </>
  );
}

/** The dialog that imports files of the project folder (mock 59 b). An import is a copy that is
 * only a proposal: nothing is approved before a person has read the text. */
export function ImportDialog(props: { project: number; onClose: () => void; onDone: () => void }) {
  const state = useImport(props);
  let first: HTMLElement | undefined;
  return (
    <TransferDialog
      title={t(I18N_KEYS.INSTR_IMPORT_TITLE)}
      onClose={props.onClose}
      first={() => first}
      actions={
        <>
          <CloseButton label={t(I18N_KEYS.INSTR_TRANSFER_CANCEL)} onClick={props.onClose} />
          <PrimaryButton
            disabled={state.busy() || state.wanted().length === 0}
            onClick={() => void state.run()}
          >
            {t(I18N_KEYS.INSTR_IMPORT_SUBMIT, { count: state.wanted().length })}
          </PrimaryButton>
        </>
      }
    >
      <ImportBody state={state} first={(el) => (first = el)} />
    </TransferDialog>
  );
}
