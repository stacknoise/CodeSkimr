import { Show, createSignal, onMount } from "solid-js";
import { errorCodeOf } from "../../shared/api/client";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ErrorNote } from "../../shared/ui/ErrorDetails";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import { autostartStatus, chooseAutostart, loadAutostart } from "./autostart";
import styles from "./SettingsScreen.module.css";

/** The switch "Start with the login" (ADR 0271): the program then runs in the tray after the
 * login, without opening the browser. It is off until the user switches it on. Where the system
 * has no tray (Linux) the switch is greyed out and says why. */
export function AutostartPanel() {
  const [failed, setFailed] = createSignal<{ code: ErrorCode | null } | null>(null);
  const fail = (error: unknown) => setFailed({ code: errorCodeOf(error) });
  onMount(() => {
    void loadAutostart().catch(fail);
  });
  const choose = (enabled: boolean) => {
    setFailed(null);
    void chooseAutostart(enabled).catch(fail);
  };
  return (
    <section class={`${styles.panel} ${styles.narrow}`}>
      <h2>{t(I18N_KEYS.SETTINGS_AUTOSTART_TITLE)}</h2>
      <p class={styles.note}>{t(I18N_KEYS.SETTINGS_AUTOSTART_NOTE)}</p>
      <Show when={autostartStatus()}>
        {(status) => (
          <ToggleSwitch
            class={styles.check}
            checked={status().enabled}
            disabled={!status().supported}
            title={status().supported ? undefined : t(I18N_KEYS.SETTINGS_AUTOSTART_UNSUPPORTED)}
            onChange={choose}
          >
            <span>{t(I18N_KEYS.SETTINGS_AUTOSTART_SWITCH)}</span>
          </ToggleSwitch>
        )}
      </Show>
      <Show when={failed()}>
        {(failure) => (
          <ErrorNote message={t(I18N_KEYS.SETTINGS_AUTOSTART_FAILED)} code={failure().code} />
        )}
      </Show>
    </section>
  );
}
