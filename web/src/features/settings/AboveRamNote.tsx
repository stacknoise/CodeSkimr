import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { MEMORY_LIMIT_KEYS, WHOLE_NUMBER } from "./consts";
import { effectiveSettings } from "./effective";
import styles from "./AboveRamNote.module.css";

/** Whether the text names more megabytes than the computer has: mostly a typing error with one
 * zero too many. A text that is no whole number does not count. */
export function aboveInstalled(draft: string, installed: number | null): boolean {
  const trimmed = draft.trim();
  return installed !== null && WHOLE_NUMBER.test(trimmed) && Number(trimmed) > installed;
}

/** The warning under a field of megabytes whose draft is above the installed memory. It only warns,
 * saving stays possible. */
export function AboveRamNote(props: { draft: string; installed: number | null }) {
  return (
    <Show when={aboveInstalled(props.draft, props.installed)}>
      <span role="status" class={styles.warning}>
        {t(I18N_KEYS.SETTINGS_INDEXER_MEMORY_ABOVE_RAM, { installed: props.installed ?? 0 })}
      </span>
    </Show>
  );
}

/** The warning in the dialog of a setting; only the settings that are a limit of memory get one. */
export function SettingMemoryNote(props: { settingKey: string; draft: string }) {
  return (
    <Show when={MEMORY_LIMIT_KEYS.includes(props.settingKey)}>
      <AboveRamNote
        draft={props.draft}
        installed={effectiveSettings()?.installed_memory_mb ?? null}
      />
    </Show>
  );
}
