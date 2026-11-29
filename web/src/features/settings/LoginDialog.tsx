import { Match, Show, Switch, createSignal, onCleanup } from "solid-js";
import { Portal } from "solid-js/web";
import { ApiError, errorCodeOf } from "../../shared/api/client";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { useKeydown } from "../../shared/keys/keydown";
import { useLayer } from "../../shared/keys/layers";
import { COPY, TONE } from "../../shared/ui/consts";
import { createCopier, type CopyState } from "../../shared/ui/copier";
import { useDialogFocus } from "../../shared/ui/dialogFocus";
import { ErrorNote } from "../../shared/ui/ErrorDetails";
import { Pill } from "../../shared/ui/Pill";
import { credentialNames } from "../projects/credentials";
import {
  LOGIN_CLIENT_FIELD_ID,
  LOGIN_DIALOG_TITLE_ID,
  LOGIN_HOST_FIELD_ID,
  LOGIN_NAME_FIELD_ID,
  LOGIN_PROVIDER,
  LOGIN_STATE,
  LOGIN_TICK_MS,
  SETTING_CANCEL_KEY,
} from "./consts";
import {
  cancelLogin,
  countdown,
  logins,
  safeLink,
  secondsLeft,
  startLogin,
  type LoginInput,
  type LoginRow,
} from "./login";
import styles from "./LoginDialog.module.css";

/** The words of a failed start: the registered message of the code, or the general one. */
function startFailure(error: unknown): { text: string; code: ErrorCode | null } {
  const code = errorCodeOf(error);
  return {
    text:
      error instanceof ApiError && code !== null
        ? errorText(code)
        : t(I18N_KEYS.SETTINGS_LOGIN_START_FAILED),
    code,
  };
}

/** What the form holds and how it starts a sign-in. */
function formState(onStarted: (id: string) => void) {
  const [provider, setProvider] = createSignal<LoginInput["provider"]>(LOGIN_PROVIDER.github);
  const [failure, setFailure] = createSignal<{ text: string; code: ErrorCode | null } | null>(null);
  const [name, setName] = createSignal("");
  const fields = { id: "", client: "", host: "" };
  const start = async () => {
    const id = fields.id.trim();
    const client = fields.client.trim();
    if (id === "" || client === "") {
      setFailure({ text: t(I18N_KEYS.SETTINGS_LOGIN_FIELDS_NEEDED), code: null });
      return;
    }
    try {
      const host = fields.host.trim();
      await startLogin({ id, provider: provider(), client_id: client, host: host || null });
      onStarted(id);
    } catch (error) {
      setFailure(startFailure(error));
    }
  };
  return { provider, setProvider, failure, fields, start, name, setName };
}

/** The two platforms to choose from. */
function Providers(props: { state: ReturnType<typeof formState> }) {
  return (
    <div class={styles.field}>
      <span class={styles.label}>{t(I18N_KEYS.SETTINGS_LOGIN_PROVIDER)}</span>
      <div class={styles.choices}>
        <Choice
          value={LOGIN_PROVIDER.github}
          label={I18N_KEYS.SETTINGS_LOGIN_PROVIDER_GITHUB}
          chosen={props.state.provider}
          onPick={props.state.setProvider}
        />
        <Choice
          value={LOGIN_PROVIDER.gitlab}
          label={I18N_KEYS.SETTINGS_LOGIN_PROVIDER_GITLAB}
          chosen={props.state.provider}
          onPick={props.state.setProvider}
        />
      </div>
    </div>
  );
}

/** Cancel and "Sign in". */
function FormActions(props: { onClose: () => void; onStart: () => void }) {
  return (
    <div class={styles.actions}>
      <button type="button" class={styles.secondary} onClick={props.onClose}>
        {t(I18N_KEYS.SETTINGS_LOGIN_CANCEL)}
      </button>
      <button type="button" class={styles.primary} onClick={props.onStart}>
        {t(I18N_KEYS.SETTINGS_LOGIN_START)}
      </button>
    </div>
  );
}

/** The note that a credential of the typed name exists and the sign-in replaces it. */
function NameExists(props: { name: () => string }) {
  return (
    <Show when={credentialNames().includes(props.name())}>
      <p class={styles.hint}>{t(I18N_KEYS.SETTINGS_LOGIN_NAME_EXISTS)}</p>
    </Show>
  );
}

/** The form: provider, name, client id and, for an own server, the address. */
function Form(props: { onStarted: (id: string) => void; onClose: () => void }) {
  const state = formState(props.onStarted);
  return (
    <>
      <p class={styles.note}>{t(I18N_KEYS.SETTINGS_LOGIN_INTRO)}</p>
      <Providers state={state} />
      <TextField
        id={LOGIN_NAME_FIELD_ID}
        label={I18N_KEYS.SETTINGS_LOGIN_NAME}
        onText={(text) => {
          state.fields.id = text;
          state.setName(text.trim());
        }}
      />
      <NameExists name={state.name} />
      <TextField
        id={LOGIN_CLIENT_FIELD_ID}
        label={I18N_KEYS.SETTINGS_LOGIN_CLIENT_ID}
        hint={I18N_KEYS.SETTINGS_LOGIN_CLIENT_ID_HINT}
        onText={(text) => (state.fields.client = text)}
      />
      <TextField
        id={LOGIN_HOST_FIELD_ID}
        label={I18N_KEYS.SETTINGS_LOGIN_HOST}
        hint={I18N_KEYS.SETTINGS_LOGIN_HOST_HINT}
        onText={(text) => (state.fields.host = text)}
      />
      <Show when={state.failure()}>
        {(found) => <ErrorNote class={styles.error} message={found().text} code={found().code} />}
      </Show>
      <FormActions onClose={props.onClose} onStart={() => void state.start()} />
    </>
  );
}

/** One of the two platforms. */
function Choice(props: {
  value: LoginInput["provider"];
  label: Parameters<typeof t>[0];
  chosen: () => LoginInput["provider"];
  onPick: (value: LoginInput["provider"]) => void;
}) {
  return (
    <button
      type="button"
      class={styles.choice}
      aria-pressed={props.chosen() === props.value}
      onClick={() => props.onPick(props.value)}
    >
      {t(props.label)}
    </button>
  );
}

/** A labelled text field with an optional hint. */
function TextField(props: {
  id: string;
  label: Parameters<typeof t>[0];
  hint?: Parameters<typeof t>[0];
  onText: (text: string) => void;
  ref?: (element: HTMLInputElement) => void;
}) {
  return (
    <div class={styles.field}>
      <label class={styles.label} for={props.id}>
        {t(props.label)}
      </label>
      <input
        id={props.id}
        ref={props.ref}
        class={styles.input}
        type="text"
        spellcheck={false}
        autocomplete="off"
        onInput={(event) => props.onText(event.currentTarget.value)}
      />
      <Show when={props.hint}>{(hint) => <span class={styles.hint}>{t(hint())}</span>}</Show>
    </div>
  );
}

/** The label of the copy button: what the last try came to, or the plain label. */
function copyLabel(state: CopyState) {
  if (state === COPY.copied) {
    return I18N_KEYS.SETTINGS_LOGIN_COPIED;
  }
  return state === COPY.failed
    ? I18N_KEYS.SETTINGS_LOGIN_COPY_FAILED
    : I18N_KEYS.SETTINGS_LOGIN_COPY_CODE;
}

/** The code, the page it is entered on, and the two buttons that help with it. */
function CodeBlock(props: { row: LoginRow }) {
  const { state, copy } = createCopier();
  const link = () => safeLink(props.row.verification_uri);
  return (
    <>
      <div class={styles.code} aria-label={t(I18N_KEYS.SETTINGS_LOGIN_CODE)}>
        {props.row.user_code}
      </div>
      <div class={styles.link}>{props.row.verification_uri}</div>
      <div class={`${styles.row} ${styles.center}`}>
        <button
          type="button"
          class={styles.secondary}
          onClick={() => copy(props.row.user_code ?? "")}
        >
          {t(copyLabel(state()))}
        </button>
        <Show when={link()}>
          {(href) => (
            <a class={styles.primary} href={href()} target="_blank" rel="noopener noreferrer">
              {t(I18N_KEYS.SETTINGS_LOGIN_OPEN_PAGE)}
            </a>
          )}
        </Show>
      </div>
    </>
  );
}

/** The state pill and the time that is left. */
function Countdown(props: { row: LoginRow }) {
  const [now, setNow] = createSignal(Date.now());
  const timer = setInterval(() => setNow(Date.now()), LOGIN_TICK_MS);
  onCleanup(() => clearInterval(timer));
  return (
    <div class={styles.row}>
      <Pill tone={TONE.warn}>{t(I18N_KEYS.SETTINGS_LOGIN_STATE_WAITING)}</Pill>
      <span class={styles.hint}>
        {t(I18N_KEYS.SETTINGS_LOGIN_EXPIRES, { time: countdown(secondsLeft(props.row, now())) })}
      </span>
    </div>
  );
}

/** The window while the platform waits: the code, the page, the countdown. */
function Waiting(props: { row: LoginRow; onClose: () => void }) {
  return (
    <>
      <h2 id={LOGIN_DIALOG_TITLE_ID} class={styles.title}>
        {t(I18N_KEYS.SETTINGS_LOGIN_WAITING_TITLE)}
      </h2>
      <p class={styles.note}>{t(I18N_KEYS.SETTINGS_LOGIN_WAITING_NOTE)}</p>
      <CodeBlock row={props.row} />
      <Countdown row={props.row} />
      <p class={styles.secret}>{t(I18N_KEYS.SETTINGS_LOGIN_SECRET_NOTE)}</p>
      <div class={styles.actions}>
        <button type="button" class={styles.danger} onClick={() => void cancelLogin(props.row.id)}>
          {t(I18N_KEYS.SETTINGS_LOGIN_CANCEL)}
        </button>
        <button type="button" class={styles.secondary} onClick={props.onClose}>
          {t(I18N_KEYS.SETTINGS_LOGIN_BACKGROUND)}
        </button>
      </div>
    </>
  );
}

/** The window after the end: stored, failed or cancelled. Closing it forgets the row. */
function Ended(props: { row: LoginRow; onClose: () => void }) {
  const title = () =>
    props.row.state === LOGIN_STATE.done
      ? I18N_KEYS.SETTINGS_LOGIN_DONE_TITLE
      : props.row.state === LOGIN_STATE.failed
        ? I18N_KEYS.SETTINGS_LOGIN_FAILED_TITLE
        : I18N_KEYS.SETTINGS_LOGIN_CANCELLED_TITLE;
  return (
    <>
      <h2 id={LOGIN_DIALOG_TITLE_ID} class={styles.title}>
        {t(title())}
      </h2>
      <Switch>
        <Match when={props.row.state === LOGIN_STATE.done}>
          <p class={styles.note}>{t(I18N_KEYS.SETTINGS_LOGIN_DONE_NOTE, { name: props.row.id })}</p>
        </Match>
        <Match when={props.row.state === LOGIN_STATE.failed}>
          <p class={styles.note}>{t(I18N_KEYS.SETTINGS_LOGIN_FAILED_NOTE)}</p>
        </Match>
        <Match when={true}>
          <p class={styles.note}>{t(I18N_KEYS.SETTINGS_LOGIN_CANCELLED_NOTE)}</p>
        </Match>
      </Switch>
      <div class={styles.actions}>
        <button type="button" class={styles.primary} onClick={props.onClose}>
          {t(I18N_KEYS.SETTINGS_LOGIN_CLOSE)}
        </button>
      </div>
    </>
  );
}

/** What the dialog shows for the sign-in it follows: the form while there is none. */
function Body(props: {
  tracked: string | null;
  onStarted: (id: string) => void;
  close: () => void;
}) {
  const row = () => logins().find((found) => found.id === props.tracked);
  return (
    <Show
      when={row()}
      fallback={
        <>
          <h2 id={LOGIN_DIALOG_TITLE_ID} class={styles.title}>
            {t(I18N_KEYS.SETTINGS_LOGIN_TITLE)}
          </h2>
          <Form onStarted={props.onStarted} onClose={props.close} />
        </>
      }
    >
      {(current) => (
        <Show
          when={current().state === LOGIN_STATE.waiting}
          fallback={<Ended row={current()} onClose={props.close} />}
        >
          <Waiting row={current()} onClose={props.close} />
        </Show>
      )}
    </Show>
  );
}

/** The dialog "Sign in with GitHub or GitLab" (mock 46 variant A, ADR 0124): first the form, then
 * the code and the page while the platform waits, then the result. `trackId` opens it on a
 * sign-in that is already running. Esc closes it; a waiting sign-in goes on in the background,
 * an ended one is forgotten. */
export function LoginDialog(props: { trackId: string | null; onClose: () => void }) {
  let dialog: HTMLDivElement | undefined;
  const [tracked, setTracked] = createSignal(props.trackId);
  const close = () => {
    const current = logins().find((found) => found.id === tracked());
    if (current !== undefined && current.state !== LOGIN_STATE.waiting) {
      void cancelLogin(current.id);
    }
    props.onClose();
  };
  useLayer(() => true);
  useKeydown((event) => event.key === SETTING_CANCEL_KEY && close());
  useDialogFocus(
    () => dialog,
    () => document.getElementById(LOGIN_NAME_FIELD_ID) ?? undefined,
  );
  return (
    <Portal>
      <div class={styles.scrim} onClick={close} />
      <div
        ref={dialog}
        class={styles.dialog}
        role="dialog"
        aria-modal="true"
        aria-labelledby={LOGIN_DIALOG_TITLE_ID}
      >
        <Body tracked={tracked()} onStarted={setTracked} close={close} />
      </div>
    </Portal>
  );
}
