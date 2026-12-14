import { ESCAPE_KEY } from "../../shared/keys/consts";
import { Show } from "solid-js";
import { Icon } from "../../shared/ui/Icon";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { BareButton, Button } from "../../shared/ui/Button";
import { busyReason, projectBusy } from "./busy";
import { RENAME_ICON, RENAME_ICON_SIZE } from "./consts";
import {
  cancelRename,
  renameSaving,
  renamingProject,
  saveRename,
  startRename,
  typeRename,
} from "./projects";
import styles from "./ProjectTable.module.css";
import { TextInput } from "../../shared/ui/TextInput";

/** The name of a project row with its rename button. While the name is edited the input, "Save" and
 * "Cancel" take its place; the typed text lives in `projects.ts`, so a new read of the list does
 * not lose it. */
export function RenameField(props: { id: number; name: string }) {
  const editing = () => renamingProject()?.id === props.id;
  const submit = (event: SubmitEvent) => {
    event.preventDefault();
    void saveRename();
  };
  return (
    <Show when={editing()}>
      <form class={styles.rename} onSubmit={submit} onClick={(event) => event.stopPropagation()}>
        <TextInput
          class={styles.renameInput}
          aria-label={t(I18N_KEYS.PROJECTS_RENAME_FIELD, { name: props.name })}
          value={renamingProject()?.text ?? ""}
          onInput={(event) => typeRename(event.currentTarget.value)}
          onKeyDown={(event) => event.key === ESCAPE_KEY && cancelRename()}
          ref={(input) => queueMicrotask(() => input.focus())}
          spellcheck={false}
        />
        <Button small type="submit" disabled={renameSaving()} aria-busy={renameSaving()}>
          {renameSaving() ? t(I18N_KEYS.PROJECTS_RENAME_SAVING) : t(I18N_KEYS.PROJECTS_RENAME_SAVE)}
        </Button>
        <Button small onClick={cancelRename}>
          {t(I18N_KEYS.PROJECTS_RENAME_CANCEL)}
        </Button>
      </form>
    </Show>
  );
}

/** The button that opens the name edit. */
export function RenameButton(props: { id: number; name: string }) {
  return (
    <Show when={renamingProject()?.id !== props.id}>
      <BareButton
        class={styles.pencil}
        aria-label={t(I18N_KEYS.PROJECTS_RENAME, { name: props.name })}
        title={busyReason(props.id) ?? t(I18N_KEYS.PROJECTS_RENAME_BUTTON)}
        disabled={projectBusy(props.id)}
        onClick={(event) => {
          event.stopPropagation();
          startRename(props.id, props.name);
        }}
      >
        <Icon name={RENAME_ICON} size={RENAME_ICON_SIZE} />
      </BareButton>
    </Show>
  );
}
