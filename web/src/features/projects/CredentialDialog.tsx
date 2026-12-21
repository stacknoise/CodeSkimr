import { createSignal, For, Show } from "solid-js";
import { SETTINGS_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, LinkButton, PrimaryButton } from "../../shared/ui/Button";
import { useDialog } from "../../shared/ui/dialogFocus";
import { Modal } from "../../shared/ui/Modal";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { Select } from "../../shared/ui/Select";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { SETTINGS_TAB } from "../settings/consts";
import { showSettingsTab } from "../settings/tab";
import { projectBusy } from "./busy";
import { CREDENTIAL_DIALOG_TITLE_ID } from "./consts";
import { credentialNames, setProjectCredential } from "./credentials";
import { failureText } from "./failure";
import { groupOf } from "./groups";
import type { Failure } from "./projects";
import type { ProjectRow } from "./types";
import styles from "./CredentialDialog.module.css";

/** The names to choose from: the stored logins, and the one the project has now even if this
 * browser does not know it. */
function choices(current: string): string[] {
  return sortedOptions(
    [...new Set([...credentialNames(), ...(current ? [current] : [])])],
    (id) => id,
  );
}

/** The choice, the saving and the failure of the dialog. */
function createChoice(row: ProjectRow, onClose: () => void) {
  const [chosen, setChosen] = createSignal(row.credential ?? "");
  const [saving, setSaving] = createSignal(false);
  const [failure, setFailure] = createSignal<Failure | null>(null);
  const busy = () => row.running || projectBusy(row.id);
  const save = async () => {
    setSaving(true);
    const problem = await setProjectCredential(row.id, chosen());
    setSaving(false);
    if (problem === null) {
      onClose();
    } else {
      setFailure(problem);
    }
  };
  return { chosen, setChosen, saving, failure, busy, save };
}

/** The dropdown with "none" and the stored logins. */
function LoginSelect(props: {
  current: string;
  value: string;
  disabled: boolean;
  onChange: (id: string) => void;
  selectRef: (el: HTMLSelectElement) => void;
}) {
  return (
    <Select
      ref={props.selectRef}
      class={styles.select}
      aria-label={t(I18N_KEYS.PROJECTS_CREDENTIAL_LABEL)}
      value={props.value}
      disabled={props.disabled}
      onChange={(event) => props.onChange(event.currentTarget.value)}
    >
      <option value="">{t(I18N_KEYS.PROJECTS_CREDENTIAL_NONE)}</option>
      <For each={choices(props.current)}>
        {(id) => (
          <option value={id} selected={id === props.value}>
            {id}
          </option>
        )}
      </For>
    </Select>
  );
}

/** The foot: the way to the stored logins, "Cancel" and "Save". */
function Foot(props: { saving: boolean; busy: boolean; onClose: () => void; onSave: () => void }) {
  const openSettings = () => {
    showSettingsTab(SETTINGS_TAB.access);
    navigate(SETTINGS_ROUTE.path);
  };
  return (
    <div class={styles.foot}>
      <LinkButton class={styles.settings} onClick={openSettings}>
        {t(I18N_KEYS.PROJECTS_CREDENTIAL_DIALOG_SETTINGS)}
      </LinkButton>
      <Button onClick={props.onClose}>{t(I18N_KEYS.PROJECTS_CREDENTIAL_DIALOG_CANCEL)}</Button>
      <PrimaryButton
        disabled={props.busy || props.saving}
        aria-busy={props.saving}
        onClick={props.onSave}
      >
        {props.saving
          ? t(I18N_KEYS.PROJECTS_CREDENTIAL_DIALOG_SAVING)
          : t(I18N_KEYS.PROJECTS_CREDENTIAL_DIALOG_SAVE)}
      </PrimaryButton>
    </div>
  );
}

/** What stands under the dropdown: the note on sub projects, on a running scan and a failure. */
function Notes(props: { row: ProjectRow; busy: boolean; failure: Failure | null }) {
  return (
    <>
      <Show when={groupOf(props.row.id)}>
        <p class={styles.note}>{t(I18N_KEYS.PROJECTS_CREDENTIAL_DIALOG_SUBS)}</p>
      </Show>
      <Show when={props.busy}>
        <p class={styles.note}>{t(I18N_KEYS.PROJECTS_CREDENTIAL_DIALOG_RUNNING)}</p>
      </Show>
      <Show when={props.failure}>
        {(problem) => <NoticeBox alert text={failureText(problem())} code={problem().code} />}
      </Show>
    </>
  );
}

/** The dialog that chooses the stored login of a Git project that exists (ADR 0267): a dropdown
 * with the stored logins and "none", the way to the settings where a login is made, and "Save".
 * Only the name is sent; the secret never reaches this dialog. */
export function CredentialDialog(props: { row: ProjectRow; onClose: () => void }) {
  const choice = createChoice(props.row, props.onClose);
  let dialog: HTMLDivElement | undefined;
  let select: HTMLSelectElement | undefined;
  useDialog(
    props.onClose,
    () => dialog,
    () => select,
  );
  return (
    <Modal
      labelledBy={CREDENTIAL_DIALOG_TITLE_ID}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <h2 id={CREDENTIAL_DIALOG_TITLE_ID} class={styles.title}>
        {t(I18N_KEYS.PROJECTS_CREDENTIAL_DIALOG_TITLE, { name: props.row.name })}
      </h2>
      <p class={styles.note}>{t(I18N_KEYS.PROJECTS_CREDENTIAL_DIALOG_NOTE)}</p>
      <LoginSelect
        current={props.row.credential ?? ""}
        value={choice.chosen()}
        disabled={choice.saving()}
        onChange={choice.setChosen}
        selectRef={(el) => (select = el)}
      />
      <Notes row={props.row} busy={choice.busy()} failure={choice.failure()} />
      <Foot
        saving={choice.saving()}
        busy={choice.busy()}
        onClose={props.onClose}
        onSave={() => void choice.save()}
      />
    </Modal>
  );
}
