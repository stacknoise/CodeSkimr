import { For, Show, createSignal } from "solid-js";
import { Portal } from "solid-js/web";
import { ApiError, errorCodeOf } from "../../shared/api/client";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { ErrorNote } from "../../shared/ui/ErrorDetails";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { TONE } from "../../shared/ui/consts";
import { useDialog } from "../../shared/ui/dialogFocus";
import { Pill } from "../../shared/ui/Pill";
import {
  CHOICE_OPTIONS,
  EDIT,
  PARAMETER_TEXTS,
  HINT_SEPARATOR,
  LIST_FIELD_ROWS,
  PREVIEW_KEYS,
  ORIGIN,
  SETTING_DIALOG_FIELD_ID,
  SETTING_DIALOG_TITLE_ID,
  SETTING_SUBMIT_KEY,
  SWITCH_OFF,
  SWITCH_ON,
  VALUE_KIND,
  VALUE_REFUSED_CODE,
} from "./consts";
import { SettingMemoryNote } from "./AboveRamNote";
import { displayValue, plainString, saveSettingValue, type EffectiveSetting } from "./effective";
import { createListPreview } from "./listPreview";
import { ListPreviewPanel } from "./ListPreviewPanel";
import { KIND_TEXTS, kindOf, linesToList, listToLines, parseEntry } from "./settingEdit";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { Select } from "../../shared/ui/Select";
import styles from "./SettingDialog.module.css";
import { TextInput } from "../../shared/ui/TextInput";
import { INPUT_MODE } from "../../shared/ui/consts";

/** What the dialog says after a failed save: a registered code if the server named one. */
function failureText(error: unknown, kindText: string, list: boolean): string {
  if (error instanceof ApiError && error.code !== null) {
    if (error.code !== VALUE_REFUSED_CODE) {
      return errorText(error.code);
    }
    return list
      ? t(I18N_KEYS.SETTINGS_SETTING_LIST_INVALID)
      : t(I18N_KEYS.SETTINGS_SETTING_INVALID, { kind: kindText });
  }
  return t(I18N_KEYS.SETTINGS_SETTING_FAILED);
}

/** What the parameter does, in a sentence or two; nothing if no text is known for the key. */
function Explanation(props: { settingKey: string }) {
  const key = () => PARAMETER_TEXTS[props.settingKey];
  return <Show when={key()}>{(message) => <p class={styles.explanation}>{t(message())}</p>}</Show>;
}

/** From when the new value counts, with the reason. */
function Applies(props: { start: boolean }) {
  return (
    <div class={styles.applies}>
      <Pill tone={TONE.accent}>
        {props.start
          ? t(I18N_KEYS.SETTINGS_SETTING_APPLIES_START)
          : t(I18N_KEYS.SETTINGS_SETTING_APPLIES_SCAN)}
      </Pill>
      <span class={styles.hint}>
        {props.start
          ? t(I18N_KEYS.SETTINGS_SETTING_APPLIES_START_NOTE)
          : t(I18N_KEYS.SETTINGS_SETTING_APPLIES_SCAN_NOTE)}
      </span>
    </div>
  );
}

/** The two values of a switch. */
const SWITCH_CHOICES = [
  { value: SWITCH_ON, label: I18N_KEYS.SETTINGS_EFFECTIVE_ON },
  { value: SWITCH_OFF, label: I18N_KEYS.SETTINGS_EFFECTIVE_OFF },
] as const;

/** The field of a list: one entry per line. */
function ListField(props: {
  text: string;
  onText: (text: string) => void;
  ref: (element: HTMLTextAreaElement) => void;
}) {
  return (
    <textarea
      id={SETTING_DIALOG_FIELD_ID}
      ref={props.ref}
      class={styles.lines}
      rows={LIST_FIELD_ROWS}
      spellcheck={false}
      value={props.text}
      onInput={(event) => props.onText(event.currentTarget.value)}
    />
  );
}

/** The dropdown of a setting that holds one of a fixed set of words, sorted by the shown text. */
function ChoiceField(props: {
  settingKey: string;
  text: string;
  onText: (text: string) => void;
  ref: (element: HTMLSelectElement) => void;
}) {
  const options = () => CHOICE_OPTIONS[props.settingKey] ?? [];
  return (
    <Select
      id={SETTING_DIALOG_FIELD_ID}
      ref={props.ref}
      value={props.text}
      onChange={(event) => props.onText(event.currentTarget.value)}
    >
      <For each={sortedOptions(options(), (choice) => t(choice.label))}>
        {(choice) => <option value={choice.value}>{t(choice.label)}</option>}
      </For>
    </Select>
  );
}

/** The dropdown of a switch: on or off, sorted by the shown text. */
function SwitchField(props: {
  text: string;
  onText: (text: string) => void;
  ref: (element: HTMLSelectElement) => void;
}) {
  return (
    <Select
      id={SETTING_DIALOG_FIELD_ID}
      ref={props.ref}
      value={props.text}
      onChange={(event) => props.onText(event.currentTarget.value)}
    >
      <For each={sortedOptions(SWITCH_CHOICES, (choice) => t(choice.label))}>
        {(choice) => <option value={choice.value}>{t(choice.label)}</option>}
      </For>
    </Select>
  );
}

/** The field of the new value: a dropdown for a switch or a fixed set of words, a text field for a
 * number, one line per entry for a list. */
function Field(props: {
  settingKey: string;
  kind: string;
  text: string;
  onText: (text: string) => void;
  onSubmit: () => void;
  ref: (element: HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement) => void;
}) {
  if (props.kind === VALUE_KIND.choice) {
    return (
      <ChoiceField
        settingKey={props.settingKey}
        text={props.text}
        onText={props.onText}
        ref={props.ref}
      />
    );
  }
  if (props.kind === VALUE_KIND.list) {
    return <ListField text={props.text} onText={props.onText} ref={props.ref} />;
  }
  if (props.kind === VALUE_KIND.switch) {
    return <SwitchField text={props.text} onText={props.onText} ref={props.ref} />;
  }
  return (
    <TextInput
      mono
      id={SETTING_DIALOG_FIELD_ID}
      ref={props.ref}
      class={styles.field}
      type="text"
      inputMode={INPUT_MODE.decimal}
      spellcheck={false}
      value={props.text}
      onInput={(event) => props.onText(event.currentTarget.value)}
      onKeyDown={(event) => event.key === SETTING_SUBMIT_KEY && props.onSubmit()}
    />
  );
}

/** The state of the dialog: the text of the field, the failure shown, and the two ways to save. */
function dialogState(setting: () => EffectiveSetting, onClose: () => void) {
  const kind = () => kindOf(setting().default, setting().key);
  const kindText = () => t(KIND_TEXTS[kind()]);
  const list = () => kind() === VALUE_KIND.list;
  const shown = () => setting().pending ?? setting().value;
  const initial = () => {
    if (list()) {
      return listToLines(shown());
    }
    return kind() === VALUE_KIND.choice ? (plainString(shown()) ?? shown()) : shown();
  };
  const [text, setText] = createSignal(initial());
  const [failure, setFailure] = createSignal<{ text: string; code: ErrorCode | null } | null>(null);
  const run = async (value: number | boolean | string | string[] | null) => {
    try {
      await saveSettingValue(setting().key, value);
      onClose();
    } catch (error) {
      setFailure({ text: failureText(error, kindText(), list()), code: errorCodeOf(error) });
    }
  };
  const save = () => {
    if (list()) {
      return void run(linesToList(text()));
    }
    if (kind() === VALUE_KIND.choice) {
      return void run(text());
    }
    const value = parseEntry(kind(), text());
    return value === null
      ? setFailure({
          text: t(I18N_KEYS.SETTINGS_SETTING_INVALID, { kind: kindText() }),
          code: null,
        })
      : void run(value);
  };
  return { kind, kindText, text, setText, failure, run, save };
}

/** Whether the entries of the list match files of a scan, so that the dialog can preview them. */
function previewable(key: string): boolean {
  return PREVIEW_KEYS.includes(key);
}

/** The preview of the draft; it exists only for the lists that match files, so that no other
 * dialog asks the server for matches. */
function PreviewColumn(props: { settingKey: string; text: () => string }) {
  const view = createListPreview(() => props.settingKey, props.text);
  return <ListPreviewPanel view={view()} />;
}

/** The field with its label and the hint: the kind of value and the default. */
function FieldRow(props: {
  setting: EffectiveSetting;
  state: ReturnType<typeof dialogState>;
  field: (element: HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement) => void;
}) {
  const state = () => props.state;
  const field = () => (
    <Field
      settingKey={props.setting.key}
      kind={state().kind()}
      text={state().text()}
      onText={state().setText}
      onSubmit={state().save}
      ref={props.field}
    />
  );
  return (
    <div class={styles.row}>
      <label class={styles.label} for={SETTING_DIALOG_FIELD_ID}>
        {t(I18N_KEYS.SETTINGS_SETTING_NEW_VALUE)}
      </label>
      <Show when={previewable(props.setting.key)} fallback={field()}>
        <div class={styles.listBody}>
          {field()}
          <PreviewColumn settingKey={props.setting.key} text={state().text} />
        </div>
      </Show>
      <SettingMemoryNote settingKey={props.setting.key} draft={state().text()} />
      <span class={styles.hint}>
        {state().kind() === VALUE_KIND.list
          ? t(I18N_KEYS.SETTINGS_SETTING_LIST_HINT)
          : state().kindText()}
        {HINT_SEPARATOR}
        {t(I18N_KEYS.SETTINGS_SETTING_DEFAULT_HINT, {
          value: displayValue({ ...props.setting, value: props.setting.default }),
        })}
      </span>
    </div>
  );
}

/** The three buttons: cancel, back to the default (only for a value saved in the app) and save. */
function Actions(props: {
  setting: EffectiveSetting;
  state: ReturnType<typeof dialogState>;
  onClose: () => void;
}) {
  const saved = () => props.setting.origin === ORIGIN.ui || props.setting.pending !== null;
  return (
    <div class={styles.actions}>
      <Button onClick={props.onClose}>{t(I18N_KEYS.SETTINGS_SETTING_CANCEL)}</Button>
      <Button
        disabled={!saved()}
        title={saved() ? undefined : t(I18N_KEYS.SETTINGS_SETTING_NOTHING_SAVED)}
        onClick={() => void props.state.run(null)}
      >
        {t(I18N_KEYS.SETTINGS_SETTING_TO_DEFAULT)}
      </Button>
      <PrimaryButton onClick={props.state.save}>{t(I18N_KEYS.SETTINGS_SETTING_SAVE)}</PrimaryButton>
    </div>
  );
}

/** The dialog "Change value" (mock 45 variant A, ADR 0118): the key, a field for the new value,
 * from when it counts, and the buttons to cancel, go back to the default and save. Enter in the
 * field saves, Esc closes the dialog. */
export function SettingDialog(props: { setting: EffectiveSetting; onClose: () => void }) {
  let dialog: HTMLDivElement | undefined;
  let field: HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement | undefined;
  const state = dialogState(() => props.setting, props.onClose);
  useDialog(
    () => props.onClose(),
    () => dialog,
    () => field,
  );
  return (
    <Portal>
      <div class={styles.scrim} onClick={props.onClose} />
      <div
        ref={dialog}
        class={previewable(props.setting.key) ? `${styles.dialog} ${styles.wide}` : styles.dialog}
        role="dialog"
        aria-modal="true"
        aria-labelledby={SETTING_DIALOG_TITLE_ID}
      >
        <h2 id={SETTING_DIALOG_TITLE_ID} class={styles.title}>
          {t(I18N_KEYS.SETTINGS_SETTING_TITLE)}
        </h2>
        <code class={styles.key}>{props.setting.key}</code>
        <Explanation settingKey={props.setting.key} />
        <FieldRow setting={props.setting} state={state} field={(element) => (field = element)} />
        <Applies start={props.setting.edit === EDIT.start} />
        <Show when={state.failure()}>
          {(found) => <ErrorNote class={styles.error} message={found().text} code={found().code} />}
        </Show>
        <Actions setting={props.setting} state={state} onClose={props.onClose} />
      </div>
    </Portal>
  );
}
