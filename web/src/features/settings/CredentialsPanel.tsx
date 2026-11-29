import { createSignal, For, onMount, Show } from "solid-js";
import { TONE } from "../../shared/ui/consts";
import { Pill } from "../../shared/ui/Pill";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { CredentialForm } from "../projects/CredentialForm";
import { credentialNames, refreshCredentials, removeCredential } from "../projects/credentials";
import { failureText } from "../projects/failure";
import { FailureDetails } from "../projects/FailureDetails";
import type { Failure } from "../projects/projects";
import { LOGIN_STATE } from "./consts";
import { cancelLogin, logins, useLoginPolling, type LoginRow } from "./login";
import { LoginDialog } from "./LoginDialog";
import styles from "./SettingsScreen.module.css";

/** One stored login with the button that removes it from the keystore. */
function Row(props: { id: string; onRemove: (id: string) => void }) {
  return (
    <li class={styles.credential}>
      <span class={styles.mono}>{props.id}</span>
      <button
        type="button"
        class={styles.field}
        aria-label={t(I18N_KEYS.SETTINGS_CREDENTIALS_REMOVE_NAMED, { name: props.id })}
        onClick={() => props.onRemove(props.id)}
      >
        {t(I18N_KEYS.SETTINGS_CREDENTIALS_REMOVE)}
      </button>
    </li>
  );
}

/** One sign-in that runs or has just ended: its state and the way back to its window. */
function LoginLine(props: { row: LoginRow; onShow: (id: string) => void }) {
  const waiting = () => props.row.state === LOGIN_STATE.waiting;
  return (
    <li class={styles.credential}>
      <span class={styles.mono}>{props.row.id}</span>
      <Pill tone={waiting() ? TONE.warn : TONE.neutral}>
        {waiting() ? t(I18N_KEYS.SETTINGS_LOGIN_IN_PROGRESS) : t(stateKey(props.row))}
      </Pill>
      <button type="button" class={styles.field} onClick={() => props.onShow(props.row.id)}>
        {t(I18N_KEYS.SETTINGS_LOGIN_SHOW)}
      </button>
      <button type="button" class={styles.field} onClick={() => void cancelLogin(props.row.id)}>
        {waiting() ? t(I18N_KEYS.SETTINGS_LOGIN_CANCEL) : t(I18N_KEYS.SETTINGS_LOGIN_DISMISS)}
      </button>
    </li>
  );
}

/** The title of an ended sign-in, as a pill text. */
function stateKey(row: LoginRow) {
  return row.state === LOGIN_STATE.done
    ? I18N_KEYS.SETTINGS_LOGIN_DONE_TITLE
    : row.state === LOGIN_STATE.failed
      ? I18N_KEYS.SETTINGS_LOGIN_FAILED_TITLE
      : I18N_KEYS.SETTINGS_LOGIN_CANCELLED_TITLE;
}

/** The button that opens the sign-in dialog, the sign-ins that run or have just ended, and the
 * dialog. */
function LoginSection() {
  useLoginPolling();
  const [dialog, setDialog] = createSignal<{ track: string | null } | null>(null);
  return (
    <>
      <div>
        <button type="button" class={styles.field} onClick={() => setDialog({ track: null })}>
          {t(I18N_KEYS.SETTINGS_LOGIN_OPEN)}
        </button>
      </div>
      <Show when={logins().length > 0}>
        <h3>{t(I18N_KEYS.SETTINGS_LOGIN_LIST_TITLE)}</h3>
        <ul class={styles.credentials}>
          <For each={logins()}>
            {(row) => <LoginLine row={row} onShow={(id) => setDialog({ track: id })} />}
          </For>
        </ul>
      </Show>
      <Show when={dialog()}>
        {(open) => <LoginDialog trackId={open().track} onClose={() => setDialog(null)} />}
      </Show>
    </>
  );
}

/** The logins for private Git repositories: store a new one, see the known ones, remove one. The
 * secret never comes back; the list shows names only. */
export function CredentialsPanel() {
  const [failure, setFailure] = createSignal<Failure | null>(null);
  onMount(() => void refreshCredentials());
  const remove = async (id: string) => {
    setFailure(await removeCredential(id));
  };
  return (
    <section class={styles.panel}>
      <h2>{t(I18N_KEYS.SETTINGS_CREDENTIALS_TITLE)}</h2>
      <p class={styles.note}>{t(I18N_KEYS.SETTINGS_CREDENTIALS_NOTE)}</p>
      <LoginSection />
      <CredentialForm open onStored={() => void refreshCredentials()} />
      <Show
        when={credentialNames().length > 0}
        fallback={<p class={styles.note}>{t(I18N_KEYS.SETTINGS_CREDENTIALS_EMPTY)}</p>}
      >
        <ul class={styles.credentials}>
          <For each={credentialNames()}>{(id) => <Row id={id} onRemove={remove} />}</For>
        </ul>
      </Show>
      <Show when={failure()}>
        {(problem) => (
          <div class={styles.note} role="alert">
            {failureText(problem())}
            <FailureDetails failure={problem()} />
          </div>
        )}
      </Show>
    </section>
  );
}
