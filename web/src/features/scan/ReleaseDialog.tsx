import { createMemo, For, type JSX, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { useDialog } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";
import { Select } from "../../shared/ui/Select";
import { TextInput } from "../../shared/ui/TextInput";
import {
  RELEASE_DIALOG_TITLE_ID,
  RELEASE_MODE,
  RELEASE_MODE_GROUP,
  RELEASE_SUBMIT_KEY,
  SHORT_COMMIT_LENGTH,
  FACT_SEPARATOR,
  type ReleaseMode,
} from "./consts";
import { FailureNote } from "./FailureNote";
import { modeText } from "./order";
import { moment } from "./moment";
import { createReleaseForm, generalFailure } from "./releaseForm";
import type { ReleaseRequest } from "./releaseDialog";
import type { SnapshotEntry } from "./types";
import styles from "./ReleaseDialog.module.css";

type Form = ReturnType<typeof createReleaseForm>;

/** The line of a snapshot in the dropdown: when it was made, its commit and how it was scanned. */
function snapshotLabel(entry: SnapshotEntry): string {
  const commit = entry.commit?.slice(0, SHORT_COMMIT_LENGTH) ?? t(I18N_KEYS.SCAN_UNAVAILABLE);
  return [moment(entry.created), commit, modeText(entry.mode)].join(FACT_SEPARATOR);
}

/** One of the two ways to create a release: a card with a radio button, a title and a sentence. */
function Option(props: {
  mode: ReleaseMode;
  form: Form;
  title: string;
  hint: string;
  children?: JSX.Element;
}) {
  const chosen = () => props.form.mode() === props.mode;
  return (
    <label class={`${styles.option} ${chosen() ? styles.chosen : ""}`}>
      <input
        type="radio"
        name={RELEASE_MODE_GROUP}
        checked={chosen()}
        disabled={props.form.busy()}
        onChange={() => props.form.setMode(props.mode)}
      />
      <span class={styles.body}>
        <strong class={styles.optionTitle}>
          {props.title}
          {props.children}
        </strong>
        <span class={styles.hint}>{props.hint}</span>
      </span>
    </label>
  );
}

/** The dropdown of the snapshots that can be adopted; choosing one chooses the way "adopt". */
function SnapshotChoice(props: { form: Form }) {
  const value = () => String(props.form.snapshot() ?? "");
  return (
    <Select
      small
      aria-label={t(I18N_KEYS.RELEASE_SNAPSHOT_LABEL)}
      disabled={props.form.busy() || props.form.choices().length === 0}
      value={value()}
      onChange={(event) => {
        props.form.setChosen(Number(event.currentTarget.value));
        props.form.setMode(RELEASE_MODE.adopt);
      }}
    >
      {/* dropdown-order: the snapshots by time, newest first, as the list shows them */}
      <For each={props.form.choices()}>
        {(entry) => <option value={entry.snapshot}>{snapshotLabel(entry)}</option>}
      </For>
    </Select>
  );
}

/** The warning under the dropdown: nothing to adopt, or a snapshot of an incremental scan. */
function AdoptNote(props: { form: Form }) {
  const incremental = createMemo(
    () =>
      props.form.mode() === RELEASE_MODE.adopt &&
      props.form.choices().find((entry) => entry.snapshot === props.form.snapshot())?.mode ===
        "incremental",
  );
  return (
    <>
      <Show when={props.form.choices().length === 0}>
        <p class={styles.warn}>{t(I18N_KEYS.RELEASE_SNAPSHOT_NONE)}</p>
      </Show>
      <Show when={incremental()}>
        <p class={styles.warn}>{t(I18N_KEYS.RELEASE_INCREMENTAL_WARNING)}</p>
      </Show>
    </>
  );
}

/** The field "Name" with the suggestion from Git. */
function NameField(props: { form: Form; first: (el: HTMLInputElement) => void }) {
  return (
    <div class={styles.field}>
      <label for="release-name" class={styles.label}>
        {t(I18N_KEYS.RELEASE_NAME_LABEL)}
      </label>
      <TextInput
        id="release-name"
        ref={props.first}
        value={props.form.name()}
        disabled={props.form.busy()}
        onInput={(event) => props.form.type(event.currentTarget.value)}
      />
      <Show when={props.form.suggestion()}>
        {(name) => (
          <span class={styles.suggest}>
            {t(I18N_KEYS.RELEASE_SUGGEST)}
            <Button small disabled={props.form.busy()} onClick={() => props.form.type(name())}>
              {name()}
            </Button>
          </span>
        )}
      </Show>
    </div>
  );
}

/** The fields "Name" and "Note"; the key Enter in one of them sends the form. */
function Fields(props: { form: Form; first: (el: HTMLInputElement) => void }) {
  const send = (event: KeyboardEvent) => {
    if (event.key === RELEASE_SUBMIT_KEY && !props.form.busy()) void props.form.submit();
  };
  return (
    <div class={styles.fields} onKeyDown={send}>
      <NameField form={props.form} first={props.first} />
      <div class={styles.field}>
        <label for="release-note" class={styles.label}>
          {t(I18N_KEYS.RELEASE_NOTE_LABEL)}
        </label>
        <TextInput
          id="release-note"
          value={props.form.note()}
          disabled={props.form.busy()}
          onInput={(event) => props.form.setNote(event.currentTarget.value)}
        />
      </div>
    </div>
  );
}

/** The foot: the rule for names, "Cancel" (or "Cancel scan" while the scan runs) and the button
 * that creates the release. */
function Foot(props: { form: Form; onClose: () => void }) {
  const disabled = () =>
    props.form.busy() ||
    props.form.offReason() !== undefined ||
    (props.form.mode() === RELEASE_MODE.adopt && props.form.snapshot() === undefined);
  return (
    <div class={styles.foot}>
      <span class={styles.rule}>
        {props.form.scanning() ? t(I18N_KEYS.RELEASE_SCANNING) : t(I18N_KEYS.RELEASE_NAME_RULE)}
      </span>
      <Show
        when={props.form.scanning()}
        fallback={
          <Button disabled={props.form.busy()} onClick={props.onClose}>
            {t(I18N_KEYS.RELEASE_CANCEL)}
          </Button>
        }
      >
        <Button onClick={props.form.cancelScan}>{t(I18N_KEYS.RELEASE_SCAN_CANCEL)}</Button>
      </Show>
      <PrimaryButton
        disabled={disabled()}
        title={props.form.offReason()}
        onClick={() => void props.form.submit()}
      >
        {t(I18N_KEYS.RELEASE_SUBMIT)}
      </PrimaryButton>
    </div>
  );
}

/** The content of the dialog: the two ways to create, the fields, the failure and the foot. */
function Body(props: { form: Form; first: (el: HTMLInputElement) => void; onClose: () => void }) {
  return (
    <>
      <h2 id={RELEASE_DIALOG_TITLE_ID} class={styles.title}>
        {t(I18N_KEYS.RELEASE_DIALOG_TITLE)}
      </h2>
      <Option
        mode={RELEASE_MODE.scan}
        form={props.form}
        title={t(I18N_KEYS.RELEASE_MODE_SCAN)}
        hint={t(I18N_KEYS.RELEASE_MODE_SCAN_HINT)}
      />
      <Option
        mode={RELEASE_MODE.adopt}
        form={props.form}
        title={t(I18N_KEYS.RELEASE_MODE_ADOPT)}
        hint={t(I18N_KEYS.RELEASE_MODE_ADOPT_HINT)}
      >
        <SnapshotChoice form={props.form} />
      </Option>
      <AdoptNote form={props.form} />
      <Fields form={props.form} first={props.first} />
      <Show when={props.form.failure()}>
        {(problem) => <FailureNote failure={problem()} general={generalFailure(problem())} />}
      </Show>
      <Foot form={props.form} onClose={props.onClose} />
    </>
  );
}

/** The dialog "Create release scan" (mock 146 b): a new full scan (the default) or an existing
 * snapshot, the name with the suggestion from Git and a note. The name is checked before a scan
 * starts, so a long scan is not run for a name that the server would refuse. */
export function ReleaseDialog(props: {
  project: number;
  request: ReleaseRequest;
  onClose: () => void;
}) {
  let dialog: HTMLDivElement | undefined;
  let name: HTMLInputElement | undefined;
  useDialog(
    props.onClose,
    () => dialog,
    () => name,
  );
  const form = createReleaseForm(props.project, props.request, props.onClose);
  return (
    <Modal
      labelledBy={RELEASE_DIALOG_TITLE_ID}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <Body form={form} first={(el) => (name = el)} onClose={props.onClose} />
    </Modal>
  );
}
