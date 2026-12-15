import { createEffect, createSignal, For, type JSX, Match, onMount, Show, Switch } from "solid-js";
import { errorCodeOf } from "../../shared/api/client";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { ToggleSwitch } from "../../shared/ui/ToggleSwitch";
import { TEXT_SPACE, TONE } from "../../shared/ui/consts";
import { ErrorNote } from "../../shared/ui/ErrorDetails";
import { Pill } from "../../shared/ui/Pill";
import {
  aiStatus,
  loadAiStatus,
  clearAiCache,
  removeAiKey,
  saveAiChoice,
  storeAiKey,
  type AiChoice,
} from "../explain/aiSetup";
import { AI_PROVIDER, type AiProvider } from "../explain/consts";
import { cx } from "../../shared/ui/cx";
import {
  AI_PROVIDERS,
  AI_TIMEOUT_MAX,
  AI_TIMEOUT_MIN,
  AI_TOKENS_MAX,
  AI_TOKENS_MIN,
  LOOPBACK_HOST,
} from "./consts";
import panel from "./SettingsScreen.module.css";
import styles from "./AiPanel.module.css";
import { TextInput } from "../../shared/ui/TextInput";
import { Select } from "../../shared/ui/Select";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { AUTOCOMPLETE_NEW_PASSWORD } from "../../shared/ui/consts";

/** What the panel says after the last action. */
const NOTE = { none: "none", saved: "saved", failed: "failed", invalid: "invalid" } as const;
type Note = (typeof NOTE)[keyof typeof NOTE];

/** Whether the draft can be sent to the server: the fields of the chosen provider are filled in and
 * the address of a local model points to this computer. The server checks the same. */
export function isUsable(choice: AiChoice): boolean {
  const seconds = choice.timeout_seconds;
  if (!Number.isInteger(seconds) || seconds < AI_TIMEOUT_MIN || seconds > AI_TIMEOUT_MAX) {
    return false;
  }
  const tokens = choice.max_output_tokens;
  if (!Number.isInteger(tokens) || tokens < AI_TOKENS_MIN || tokens > AI_TOKENS_MAX) {
    return false;
  }
  if (choice.provider === AI_PROVIDER.local) {
    const host = hostOf(choice.local_endpoint);
    return choice.local_model.trim() !== "" && host !== null && LOOPBACK_HOST.test(host);
  }
  return choice.anthropic_model.trim() !== "";
}

/** The host part of an address, or `null` if the text is no address. */
function hostOf(address: string): string | null {
  try {
    return new URL(address.trim()).hostname;
  } catch {
    return null;
  }
}

/** The choice with `part` over it. */
function changed(choice: AiChoice, part: Partial<AiChoice>): AiChoice {
  return { ...choice, ...part };
}

/** The text field of one value. */
function TextField(props: { label: string; value: string; onInput: (text: string) => void }) {
  return (
    <label class={styles.field}>
      <span>{props.label}</span>
      <TextInput
        mono
        class={styles.input}
        value={props.value}
        spellcheck={false}
        onInput={(event) => props.onInput(event.currentTarget.value)}
      />
    </label>
  );
}

/** The state of the field that takes a new key: the key leaves the page whatever the answer. */
function KeyEditor(props: { onDone: (code: ErrorCode | null) => void; onCancel: () => void }) {
  let field: HTMLInputElement | undefined;
  const store = async () => {
    const key = field?.value ?? "";
    try {
      await storeAiKey(key);
      props.onDone(null);
    } catch (error) {
      props.onDone(errorCodeOf(error));
    } finally {
      if (field) {
        field.value = "";
      }
    }
  };
  return (
    <div class={styles.row}>
      <TextInput
        mono
        ref={field}
        class={styles.input}
        type="password"
        aria-label={t(I18N_KEYS.SETTINGS_AI_KEY_FIELD)}
        placeholder={t(I18N_KEYS.SETTINGS_AI_KEY_FIELD)}
        spellcheck={false}
        autocomplete={AUTOCOMPLETE_NEW_PASSWORD}
      />
      <PrimaryButton onClick={() => void store()}>
        {t(I18N_KEYS.SETTINGS_AI_KEY_SAVE)}
      </PrimaryButton>
      <Button onClick={props.onCancel}>{t(I18N_KEYS.SETTINGS_AI_KEY_CANCEL)}</Button>
    </div>
  );
}

/** Runs a call of the panel and tells `onFailed` how it went: `null` when it worked, else the code. */
async function attempt(
  call: () => Promise<unknown>,
  onFailed: (code: ErrorCode | null) => void,
): Promise<void> {
  try {
    await call();
    onFailed(null);
  } catch (error) {
    onFailed(errorCodeOf(error));
  }
}

/** Whether a key is stored and the buttons that change or remove it. */
function KeyActions(props: { onChange: () => void; onFailed: (code: ErrorCode | null) => void }) {
  const stored = () => aiStatus()?.key_stored === true;
  const remove = () => attempt(removeAiKey, props.onFailed);
  return (
    <div class={styles.row}>
      <Pill tone={stored() ? TONE.good : TONE.neutral}>
        {stored() ? t(I18N_KEYS.SETTINGS_AI_KEY_STORED) : t(I18N_KEYS.SETTINGS_AI_KEY_MISSING)}
      </Pill>
      <Button onClick={props.onChange}>
        {stored() ? t(I18N_KEYS.SETTINGS_AI_KEY_CHANGE) : t(I18N_KEYS.SETTINGS_AI_KEY_ADD)}
      </Button>
      <Show when={stored()}>
        <Button onClick={() => void remove()}>{t(I18N_KEYS.SETTINGS_AI_KEY_REMOVE)}</Button>
      </Show>
    </div>
  );
}

/** The key row: the state of the key, or the field that takes a new one. */
function KeyRow(props: { onFailed: (code: ErrorCode | null) => void }) {
  const [editing, setEditing] = createSignal(false);
  return (
    <div class={styles.field}>
      <span>{t(I18N_KEYS.SETTINGS_AI_KEY)}</span>
      <Show
        when={!editing()}
        fallback={
          <KeyEditor
            onCancel={() => setEditing(false)}
            onDone={(code) => {
              props.onFailed(code);
              setEditing(code !== null);
            }}
          />
        }
      >
        <KeyActions onChange={() => setEditing(true)} onFailed={props.onFailed} />
      </Show>
    </div>
  );
}

/** A group of the form as a card with its title and, if there is one, a line under it. */
function Card(props: { title?: string; note?: string; children: JSX.Element }) {
  return (
    <section class={styles.card}>
      <Show when={props.title !== undefined}>
        <h3 class={styles.cardTitle}>{props.title}</h3>
      </Show>
      <Show when={props.note !== undefined}>
        <p class={panel.note}>{props.note}</p>
      </Show>
      {props.children}
    </section>
  );
}

/** The help text under a field, in the column of the fields. */
function Hint(props: { children: JSX.Element }) {
  return <p class={cx(panel.note, styles.hint)}>{props.children}</p>;
}

/** The result of the last action. */
function Result(props: { note: Note; code: ErrorCode | null }) {
  return (
    <>
      <Show when={props.note === NOTE.saved}>
        <p role="status" class={panel.note}>
          {t(I18N_KEYS.SETTINGS_AI_SAVED)}
        </p>
      </Show>
      <Show when={props.note === NOTE.invalid}>
        <p role="alert" class={styles.error}>
          {t(I18N_KEYS.SETTINGS_AI_INVALID)}
        </p>
      </Show>
      <Show when={props.note === NOTE.failed}>
        <ErrorNote
          class={styles.error}
          message={t(I18N_KEYS.SETTINGS_AI_FAILED)}
          code={props.code}
        />
      </Show>
    </>
  );
}

/** The draft of the choices, the last result and the actions on them. */
function useDraft(saved: () => AiChoice) {
  const [draft, setDraft] = createSignal<AiChoice>(saved());
  const [note, setNote] = createSignal<Note>(NOTE.none);
  const [code, setCode] = createSignal<ErrorCode | null>(null);
  createEffect(() => setDraft(saved()));
  const part = (next: Partial<AiChoice>) => {
    setDraft(changed(draft(), next));
    setNote(NOTE.none);
  };
  const save = async () => {
    if (!isUsable(draft())) {
      setNote(NOTE.invalid);
      return;
    }
    try {
      await saveAiChoice(draft());
      setNote(NOTE.saved);
    } catch (error) {
      setCode(errorCodeOf(error));
      setNote(NOTE.failed);
    }
  };
  const keyFailed = (problem: ErrorCode | null) => {
    setCode(problem);
    setNote(problem === null ? NOTE.none : NOTE.failed);
  };
  const reset = () => {
    setDraft(saved());
    setNote(NOTE.none);
  };
  return { draft, note, code, part, save, keyFailed, reset };
}

/** The buttons under the form and the line about the key store. */
function FormButtons(props: { onSave: () => void; onReset: () => void }) {
  return (
    <div class={styles.row}>
      <PrimaryButton onClick={props.onSave}>{t(I18N_KEYS.SETTINGS_AI_SAVE)}</PrimaryButton>
      <Button onClick={props.onReset}>{t(I18N_KEYS.SETTINGS_AI_RESET)}</Button>
      <span class={panel.note}>{t(I18N_KEYS.SETTINGS_AI_KEYCHAIN_NOTE)}</span>
    </div>
  );
}

/** A whole number of the AI explanation: its label, its unit, its range and the help under it. */
function NumberRow(props: {
  label: string;
  unit: string;
  note: string;
  range: readonly [number, number];
  value: number;
  onInput: (value: number) => void;
}) {
  return (
    <>
      <div class={styles.field}>
        <span>{props.label}</span>
        <div class={styles.row}>
          <TextInput
            mono
            class={cx(styles.input, styles.short)}
            type="number"
            aria-label={props.label}
            min={props.range[0]}
            max={props.range[1]}
            step={1}
            value={props.value}
            onInput={(event) => props.onInput(event.currentTarget.valueAsNumber)}
          />
          <span class={panel.muted}>{props.unit}</span>
        </div>
      </div>
      <Hint>{props.note}</Hint>
    </>
  );
}

/** The kept explanations and the button that forgets them. */
function CacheRow(props: { onFailed: (code: ErrorCode | null) => void }) {
  const kept = () => aiStatus()?.cached_answers ?? 0;
  const forget = () => attempt(clearAiCache, props.onFailed);
  return (
    <>
      <div class={styles.field}>
        <span>{t(I18N_KEYS.SETTINGS_AI_CACHE)}</span>
        <div class={styles.row}>
          <Pill tone={TONE.neutral}>{t(I18N_KEYS.SETTINGS_AI_CACHE_COUNT, { count: kept() })}</Pill>
          <Button
            disabled={kept() === 0}
            title={kept() === 0 ? t(I18N_KEYS.SETTINGS_AI_CACHE_EMPTY) : undefined}
            onClick={() => void forget()}
          >
            {t(I18N_KEYS.SETTINGS_AI_CACHE_CLEAR)}
          </Button>
        </div>
      </div>
      <Hint>{t(I18N_KEYS.SETTINGS_AI_CACHE_NOTE)}</Hint>
    </>
  );
}

/** The two number fields of the limits card. */
function LimitsCard(props: { draft: AiChoice; onChange: (part: Partial<AiChoice>) => void }) {
  return (
    <Card title={t(I18N_KEYS.SETTINGS_AI_LIMITS_TITLE)} note={t(I18N_KEYS.SETTINGS_AI_LIMITS_NOTE)}>
      <NumberRow
        label={t(I18N_KEYS.SETTINGS_AI_TIMEOUT)}
        unit={t(I18N_KEYS.SETTINGS_AI_TIMEOUT_UNIT)}
        note={t(I18N_KEYS.SETTINGS_AI_TIMEOUT_NOTE)}
        range={[AI_TIMEOUT_MIN, AI_TIMEOUT_MAX]}
        value={props.draft.timeout_seconds}
        onInput={(timeout_seconds) => props.onChange({ timeout_seconds })}
      />
      <NumberRow
        label={t(I18N_KEYS.SETTINGS_AI_TOKENS)}
        unit={t(I18N_KEYS.SETTINGS_AI_TOKENS_UNIT)}
        note={t(I18N_KEYS.SETTINGS_AI_TOKENS_NOTE)}
        range={[AI_TOKENS_MIN, AI_TOKENS_MAX]}
        value={props.draft.max_output_tokens}
        onInput={(max_output_tokens) => props.onChange({ max_output_tokens })}
      />
    </Card>
  );
}

/** The switch that allows the AI explanation and the notice about what is sent. */
function AllowCard(props: { enabled: boolean; onChange: (enabled: boolean) => void }) {
  return (
    <>
      <Card>
        <ToggleSwitch checked={props.enabled} onChange={props.onChange}>
          <span>
            <b>{t(I18N_KEYS.SETTINGS_AI_ENABLED)}</b>
            {TEXT_SPACE}
            <span class={panel.muted}>{t(I18N_KEYS.SETTINGS_AI_ENABLED_NOTE)}</span>
          </span>
        </ToggleSwitch>
      </Card>
      <p class={styles.privacy}>
        <b>{t(I18N_KEYS.SETTINGS_AI_PRIVACY_TITLE)}:</b> {t(I18N_KEYS.SETTINGS_AI_PRIVACY)}
      </p>
    </>
  );
}

/** The form (mock 102 A): the cards of the choices, the key and the buttons. */
function Form(props: { saved: AiChoice }) {
  const state = useDraft(() => props.saved);
  return (
    <>
      <AllowCard enabled={state.draft().enabled} onChange={(enabled) => state.part({ enabled })} />
      <Card
        title={t(I18N_KEYS.SETTINGS_AI_PROVIDER_GROUP)}
        note={t(I18N_KEYS.SETTINGS_AI_PROVIDER_NOTE)}
      >
        <ProviderFields draft={state.draft()} onChange={state.part} onKeyFailed={state.keyFailed} />
      </Card>
      <LimitsCard draft={state.draft()} onChange={state.part} />
      <Card>
        <CacheRow onFailed={state.keyFailed} />
      </Card>
      <FormButtons onSave={() => void state.save()} onReset={state.reset} />
      <Result note={state.note()} code={state.code()} />
    </>
  );
}

/** The fields that belong to one provider. */
function FieldsOf(props: {
  provider: AiProvider;
  draft: AiChoice;
  onChange: (part: Partial<AiChoice>) => void;
  onKeyFailed: (code: ErrorCode | null) => void;
}) {
  return (
    <Switch>
      <Match when={props.provider === AI_PROVIDER.anthropic}>
        <KeyRow onFailed={props.onKeyFailed} />
        <TextField
          label={t(I18N_KEYS.SETTINGS_AI_MODEL)}
          value={props.draft.anthropic_model}
          onInput={(anthropic_model) => props.onChange({ anthropic_model })}
        />
      </Match>
      <Match when={props.provider === AI_PROVIDER.local}>
        <TextField
          label={t(I18N_KEYS.SETTINGS_AI_ENDPOINT)}
          value={props.draft.local_endpoint}
          onInput={(local_endpoint) => props.onChange({ local_endpoint })}
        />
        <TextField
          label={t(I18N_KEYS.SETTINGS_AI_MODEL)}
          value={props.draft.local_model}
          onInput={(local_model) => props.onChange({ local_model })}
        />
      </Match>
    </Switch>
  );
}

/** The dropdown of the provider, what it means, and the fields of the chosen provider only. */
function ProviderFields(props: {
  draft: AiChoice;
  onChange: (part: Partial<AiChoice>) => void;
  onKeyFailed: (code: ErrorCode | null) => void;
}) {
  const entries = () => sortedOptions(AI_PROVIDERS, (entry) => t(entry.title));
  const chosen = () => AI_PROVIDERS.find((entry) => entry.provider === props.draft.provider);
  return (
    <>
      <label class={styles.field}>
        <span>{t(I18N_KEYS.SETTINGS_AI_PROVIDER_GROUP)}</span>
        <Select
          class={styles.select}
          value={props.draft.provider}
          onChange={(event) =>
            props.onChange({ provider: event.currentTarget.value as AiProvider })
          }
        >
          <For each={entries()}>
            {(entry) => (
              <option value={entry.provider} selected={entry.provider === props.draft.provider}>
                {t(entry.title)}
              </option>
            )}
          </For>
        </Select>
      </label>
      <Show when={chosen()}>{(entry) => <Hint>{t(entry().note)}</Hint>}</Show>
      <FieldsOf {...props} provider={props.draft.provider} />
    </>
  );
}

/** The settings of the AI explanation (ADR 0187, mock 77 A): on or off, the provider, the key in the
 * key store, the model and the address of a local model, in cards (mock 102 A). The key never comes
 * back to the page. */
export function AiPanel() {
  onMount(() => void loadAiStatus());
  return (
    <section class={panel.panel}>
      <h2>{t(I18N_KEYS.SETTINGS_AI_TITLE)}</h2>
      <p class={panel.note}>{t(I18N_KEYS.SETTINGS_AI_NOTE)}</p>
      <Show
        when={aiStatus()}
        fallback={<p class={panel.note}>{t(I18N_KEYS.SETTINGS_AI_LOAD_FAILED)}</p>}
      >
        {(status) => <Form saved={status()} />}
      </Show>
    </section>
  );
}
