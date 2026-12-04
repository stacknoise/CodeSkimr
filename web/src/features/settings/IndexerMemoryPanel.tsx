import { For, Show, createMemo, createSignal, onMount } from "solid-js";
import { errorCodeOf } from "../../shared/api/client";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ErrorNote } from "../../shared/ui/ErrorDetails";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import {
  GENERAL_MEMORY_KEY,
  INDEXER_MEMORY_ID_PREFIX,
  INDEXER_MEMORY_MAX,
  INDEXER_MEMORY_PREFIX,
  ORIGIN,
} from "./consts";
import { effectiveSettings, loadEffectiveSettings, type EffectiveSetting } from "./effective";
import { loadUiSettings, saveIndexerMemory, uiSettings } from "./indexerMemory";
import styles from "./IndexerMemoryPanel.module.css";

/** What a row says below its buttons after the last action. */
const NOTE = { none: "none", saved: "saved", failed: "failed", invalid: "invalid" } as const;
type Note = (typeof NOTE)[keyof typeof NOTE];

const WHOLE_NUMBER = /^\d+$/;

/** The megabytes in a text, or `null` if the text is not a whole number the server accepts. */
export function parseMegabytes(text: string): number | null {
  const trimmed = text.trim();
  if (!WHOLE_NUMBER.test(trimmed)) {
    return null;
  }
  const value = Number(trimmed);
  return value <= INDEXER_MEMORY_MAX ? value : null;
}

/** Whether the draft names more megabytes than the computer has: mostly a typing error. The value is
 * still accepted, the note only warns. */
function aboveInstalled(draft: string, installed: number | null): boolean {
  const megabytes = parseMegabytes(draft);
  return installed !== null && megabytes !== null && megabytes > installed;
}

/** The text that says what the indexer does at `0`, or the empty text for any other value. */
function followsText(draft: string, general: string): string {
  return draft.trim() === "0"
    ? t(I18N_KEYS.SETTINGS_INDEXER_MEMORY_FOLLOWS, { limit: general })
    : "";
}

/** The general limit as text and the installed memory in MB, which the rows compare with. */
interface Limits {
  general: string;
  installed: number | null;
}

/** The words after the buttons of a row: what 0 means, the flag, and the result of the last
 * action. */
function Notes(props: { state: RowState; byFlag: boolean; limits: Limits }) {
  return (
    <>
      <Show when={aboveInstalled(props.state.draft(), props.limits.installed)}>
        <span role="status" class={styles.warning}>
          {t(I18N_KEYS.SETTINGS_INDEXER_MEMORY_ABOVE_RAM, {
            installed: props.limits.installed ?? 0,
          })}
        </span>
      </Show>
      <span class={styles.muted}>{followsText(props.state.draft(), props.limits.general)}</span>
      <Show when={props.byFlag}>
        <span class={styles.muted}>{t(I18N_KEYS.SETTINGS_INDEXER_MEMORY_BY_FLAG)}</span>
      </Show>
      <Show when={props.state.note() === NOTE.saved}>
        <span role="status" class={styles.muted}>
          {t(I18N_KEYS.SETTINGS_INDEXER_MEMORY_SAVED)}
        </span>
      </Show>
      <Show when={props.state.note() === NOTE.failed}>
        <ErrorNote
          class={styles.error}
          message={t(I18N_KEYS.SETTINGS_INDEXER_MEMORY_FAILED)}
          code={props.state.code()}
        />
      </Show>
      <Show when={props.state.note() === NOTE.invalid}>
        <span role="alert" class={styles.error}>
          {t(I18N_KEYS.SETTINGS_INDEXER_MEMORY_INVALID, { max: INDEXER_MEMORY_MAX })}
        </span>
      </Show>
    </>
  );
}

type RowState = ReturnType<typeof rowState>;

/** The text of the field, the last result and the two actions of one indexer. */
function rowState(name: () => string, shown: () => string) {
  const [edited, setEdited] = createSignal<string | null>(null);
  const [note, setNote] = createSignal<Note>(NOTE.none);
  const [code, setCode] = createSignal<ErrorCode | null>(null);
  const run = async (megabytes: number | null) => {
    try {
      await saveIndexerMemory(name(), megabytes);
      setEdited(null);
      setNote(NOTE.saved);
    } catch (error) {
      setCode(errorCodeOf(error));
      setNote(NOTE.failed);
    }
  };
  const draft = () => edited() ?? shown();
  const save = () => {
    const megabytes = parseMegabytes(draft());
    if (megabytes === null) {
      setNote(NOTE.invalid);
      return;
    }
    void run(megabytes);
  };
  const type = (text: string) => {
    setEdited(text);
    setNote(NOTE.none);
  };
  return { draft, note, code, save, type, forget: () => void run(null) };
}

/** The two buttons of a row: save, and, if a value is saved, go back to the default. */
function Buttons(props: { saved: boolean; byFlag: boolean; save: () => void; forget: () => void }) {
  return (
    <>
      <PrimaryButton
        disabled={props.byFlag}
        title={props.byFlag ? t(I18N_KEYS.SETTINGS_EFFECTIVE_BY_FLAG) : undefined}
        onClick={props.save}
      >
        {t(I18N_KEYS.SETTINGS_INDEXER_MEMORY_SAVE)}
      </PrimaryButton>
      <Show when={props.saved}>
        <Button
          disabled={props.byFlag}
          title={props.byFlag ? t(I18N_KEYS.SETTINGS_EFFECTIVE_BY_FLAG) : undefined}
          onClick={props.forget}
        >
          {t(I18N_KEYS.SETTINGS_INDEXER_MEMORY_RESET)}
        </Button>
      </Show>
    </>
  );
}

/** The text field for the megabytes of one indexer. */
function MemoryField(props: {
  id: string;
  name: string;
  value: string;
  disabled: boolean;
  onInput: (text: string) => void;
}) {
  return (
    <input
      id={props.id}
      class={styles.field}
      type="text"
      inputmode="numeric"
      aria-label={t(I18N_KEYS.SETTINGS_INDEXER_MEMORY_FIELD, { name: props.name })}
      value={props.value}
      disabled={props.disabled}
      onInput={(event) => props.onInput(event.currentTarget.value)}
    />
  );
}

function Row(props: { name: string; setting: EffectiveSetting | undefined; limits: Limits }) {
  const saved = () => uiSettings()?.indexer_memory_mb[props.name];
  const state = rowState(
    () => props.name,
    () => String(saved() ?? props.setting?.value ?? ""),
  );
  const byFlag = () => props.setting?.origin === ORIGIN.cli;
  const id = () => `${INDEXER_MEMORY_ID_PREFIX}${props.name}`;
  return (
    <li class={styles.row}>
      <label class={styles.name} for={id()}>
        {props.name}
      </label>
      <MemoryField
        id={id()}
        name={props.name}
        value={state.draft()}
        disabled={byFlag()}
        onInput={state.type}
      />
      <div class={styles.actions}>
        <Buttons
          saved={saved() !== undefined}
          byFlag={byFlag()}
          save={state.save}
          forget={state.forget}
        />
        <Notes state={state} byFlag={byFlag()} limits={props.limits} />
      </div>
    </li>
  );
}

/** The memory limit per indexer of level 2 (ADR 0100, ADR 0103). The values come from the
 * effective settings, the saved ones from the server; a saved value counts from the next start. */
export function IndexerMemoryPanel() {
  onMount(() => {
    void loadEffectiveSettings();
    void loadUiSettings();
  });
  const names = createMemo(
    () =>
      effectiveSettings()
        ?.settings.filter((setting) => setting.key.startsWith(INDEXER_MEMORY_PREFIX))
        .map((setting) => setting.key.slice(INDEXER_MEMORY_PREFIX.length)) ?? [],
  );
  const settingOf = (name: string) =>
    effectiveSettings()?.settings.find(
      (setting) => setting.key === `${INDEXER_MEMORY_PREFIX}${name}`,
    );
  const general = () =>
    effectiveSettings()?.settings.find((setting) => setting.key === GENERAL_MEMORY_KEY)?.value ??
    "";
  const limits = (): Limits => ({
    general: general(),
    installed: effectiveSettings()?.installed_memory_mb ?? null,
  });
  return (
    <section class={styles.panel} aria-label={t(I18N_KEYS.SETTINGS_INDEXER_MEMORY_TITLE)}>
      <div>
        <h2>{t(I18N_KEYS.SETTINGS_INDEXER_MEMORY_TITLE)}</h2>
        <p class={styles.note}>{t(I18N_KEYS.SETTINGS_INDEXER_MEMORY_NOTE)}</p>
      </div>
      <ul class={styles.rows}>
        <For each={names()}>
          {(name) => <Row name={name} setting={settingOf(name)} limits={limits()} />}
        </For>
      </ul>
    </section>
  );
}
