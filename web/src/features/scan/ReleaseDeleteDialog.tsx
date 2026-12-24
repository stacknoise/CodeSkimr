import { createSignal, Show } from "solid-js";
import { runCommand } from "../../shared/api/commands";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, DangerFilledButton } from "../../shared/ui/Button";
import { useDialog } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";
import { TextInput } from "../../shared/ui/TextInput";
import { refreshProjects } from "../projects/projects";
import { COMMAND_RELEASES_DELETE, RELEASE_DELETE_TITLE_ID, RELEASE_SUBMIT_KEY } from "./consts";
import { createCommandRun } from "./commandRun";
import { FailureNote } from "./FailureNote";
import { nameConfirmed } from "./releases";
import type { ReleaseEntry } from "./types";
import styles from "./ReleaseDialog.module.css";

/** The state of deleting: the typed name and the call that deletes the release. */
function createDeletion(project: number, release: ReleaseEntry, onDone: () => void) {
  const [typed, setTyped] = createSignal("");
  const call = createCommandRun(async () => {
    await runCommand(COMMAND_RELEASES_DELETE, {
      project,
      snapshot: release.snapshot,
      typed: typed(),
    });
    await refreshProjects();
  }, onDone);
  return { typed, setTyped, ...call };
}

type Deletion = ReturnType<typeof createDeletion>;

/** The field for the typed name; the key Enter deletes when the name is right. */
function TypedField(props: {
  deletion: Deletion;
  input: (el: HTMLInputElement) => void;
  ready: boolean;
}) {
  return (
    <div
      class={styles.field}
      onKeyDown={(event) => {
        if (event.key === RELEASE_SUBMIT_KEY && props.ready) void props.deletion.run();
      }}
    >
      <label for="release-typed" class={styles.label}>
        {t(I18N_KEYS.RELEASE_DELETE_LABEL)}
      </label>
      <TextInput
        id="release-typed"
        ref={props.input}
        value={props.deletion.typed()}
        onInput={(event) => props.deletion.setTyped(event.currentTarget.value)}
      />
    </div>
  );
}

/** The content: the question, the field for the name, the failure and the buttons. "Delete" is on
 * only when the typed text is the name of the release. */
function Body(props: {
  release: ReleaseEntry;
  deletion: Deletion;
  input: (el: HTMLInputElement) => void;
  onClose: () => void;
}) {
  const ready = () =>
    nameConfirmed(props.deletion.typed(), props.release) && !props.deletion.busy();
  return (
    <>
      <h2 id={RELEASE_DELETE_TITLE_ID} class={styles.title}>
        {t(I18N_KEYS.RELEASE_DELETE_HEADING, { name: props.release.name })}
      </h2>
      <p class={styles.hint}>{t(I18N_KEYS.RELEASE_DELETE_BODY)}</p>
      <TypedField {...props} ready={ready()} />
      <Show when={props.deletion.failure()}>
        {(problem) => <FailureNote failure={problem()} general={I18N_KEYS.RELEASE_DELETE_FAILED} />}
      </Show>
      <div class={styles.foot}>
        <span class={styles.rule} />
        <Button onClick={props.onClose}>{t(I18N_KEYS.RELEASE_DELETE_CANCEL)}</Button>
        <DangerFilledButton disabled={!ready()} onClick={() => void props.deletion.run()}>
          {t(I18N_KEYS.RELEASE_DELETE_CONFIRM)}
        </DangerFilledButton>
      </div>
    </>
  );
}

/** The question before a release is deleted for good: the user types its name, and only then
 * "Delete" is on (ADR 0290). The server checks the name again (`PRJ-133`). */
export function ReleaseDeleteDialog(props: {
  project: number;
  release: ReleaseEntry;
  onClose: () => void;
}) {
  let dialog: HTMLDivElement | undefined;
  let input: HTMLInputElement | undefined;
  useDialog(
    props.onClose,
    () => dialog,
    () => input,
  );
  const deletion = createDeletion(props.project, props.release, props.onClose);
  return (
    <Modal
      labelledBy={RELEASE_DELETE_TITLE_ID}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <Body
        release={props.release}
        deletion={deletion}
        input={(el) => (input = el)}
        onClose={props.onClose}
      />
    </Modal>
  );
}
