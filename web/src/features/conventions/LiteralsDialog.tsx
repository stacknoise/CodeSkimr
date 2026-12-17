import { createSignal, type JSX, Show } from "solid-js";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Modal } from "../../shared/ui/Modal";
import { useDialog } from "../../shared/ui/dialogFocus";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import {
  EMPTY_TEXT_MARK,
  ENTRY_SEPARATOR,
  LIST_JOIN,
  LITERAL_FIELD_ROWS,
  LITERALS_DIALOG_TITLE_ID,
  NUMBER_ENTRY,
} from "./consts";
import { meaningOf, nameOf } from "./ruleTexts";
import { clearRuleSaveFailure, ruleSaveFailed, saveRuleChanges } from "./ruleSettings";
import type { RuleSetting } from "./types";
import styles from "./RuleLimitDialog.module.css";

/** The entries of a field: one per line, without empty lines and repeats. */
export function entriesOf(text: string): string[] {
  const lines = text
    .split(ENTRY_SEPARATOR)
    .map((line) => line.replace(/\r$/, ""))
    .filter((line) => line.trim() !== "");
  return [...new Set(lines)];
}

/** The texts as the field shows them: the empty text as two quotes. */
export function fieldTexts(strings: readonly string[]): string {
  return strings.map((text) => (text === "" ? EMPTY_TEXT_MARK : text)).join(ENTRY_SEPARATOR);
}

/** The texts of the field: two quotes alone are the empty text. */
export function textsOfField(text: string): string[] {
  return entriesOf(text).map((entry) => (entry === EMPTY_TEXT_MARK ? "" : entry));
}

/** Whether two lists hold the same entries, whatever the order. */
export function sameEntries(first: readonly string[], second: readonly string[]): boolean {
  const left = new Set(first);
  const right = new Set(second);
  return left.size === right.size && [...left].every((entry) => right.has(entry));
}

/** The entries of the field of numbers that are no number; trimmed, as they are written. */
export function badNumbers(entries: readonly string[]): string[] {
  return entries.filter((entry) => !NUMBER_ENTRY.test(entry.trim()));
}

/** One field with its label and hint. */
function Field(props: {
  label: string;
  hint: string;
  text: string;
  invalid: boolean;
  onText: (text: string) => void;
}) {
  return (
    <label class={styles.field}>
      <span class={styles.label}>{props.label}</span>
      <textarea
        class={styles.lines}
        rows={LITERAL_FIELD_ROWS}
        spellcheck={false}
        aria-invalid={props.invalid}
        value={props.text}
        onInput={(event) => props.onText(event.currentTarget.value)}
      />
      <span class={styles.hint}>{props.hint}</span>
    </label>
  );
}

/** The title of the dialog. */
function Head(props: { rule: RuleSetting }) {
  return (
    <>
      <h2 id={LITERALS_DIALOG_TITLE_ID} class={styles.title}>
        {t(I18N_KEYS.CONVENTIONS_LITERALS_TITLE, { rule: nameOf(props.rule) })}
      </h2>
    </>
  );
}

/** The failure of the last save, in words; `null` if there is none. */
function failureText(): string | null {
  const failed = ruleSaveFailed();
  if (failed === undefined) return null;
  return failed === null ? t(I18N_KEYS.CONVENTIONS_RULES_SAVE_FAILED) : errorText(failed);
}

/** The two fields with the note about wrong numbers and the failure of the last save. */
function Fields(props: {
  rule: RuleSetting;
  numbers: string;
  strings: string;
  bad: readonly string[];
  onNumbers: (text: string) => void;
  onStrings: (text: string) => void;
}) {
  return (
    <>
      <p class={styles.explain}>{meaningOf(props.rule.id)}</p>
      <Field
        label={t(I18N_KEYS.CONVENTIONS_LITERALS_NUMBERS)}
        hint={t(I18N_KEYS.CONVENTIONS_LITERALS_NUMBERS_HINT)}
        text={props.numbers}
        invalid={props.bad.length > 0}
        onText={props.onNumbers}
      />
      <Show when={props.bad.length > 0}>
        <p class={`${styles.hint} ${styles.invalid}`} role="alert">
          {t(I18N_KEYS.CONVENTIONS_LITERALS_NUMBERS_BAD, { entries: props.bad.join(LIST_JOIN) })}
        </p>
      </Show>
      <Field
        label={t(I18N_KEYS.CONVENTIONS_LITERALS_STRINGS)}
        hint={t(I18N_KEYS.CONVENTIONS_LITERALS_STRINGS_HINT)}
        text={props.strings}
        invalid={false}
        onText={props.onStrings}
      />
      <Show when={failureText()}>{(text) => <p class={styles.error}>{text()}</p>}</Show>
    </>
  );
}

/** What a button of the foot writes: both lists. */
type Write = (numbers: string[], strings: string[]) => void;

/** The buttons: back to the default, cancel and save. */
function Foot(props: {
  isDefault: boolean;
  busy: boolean;
  invalid: boolean;
  onClose: () => void;
  onWrite: () => void;
  onReset: () => void;
}) {
  return (
    <div class={styles.foot}>
      <span class={styles.promise}>{t(I18N_KEYS.CONVENTIONS_DIALOG_PROMISE)}</span>
      <Button disabled={props.busy || props.isDefault} onClick={props.onReset}>
        {t(I18N_KEYS.CONVENTIONS_DIALOG_RESET)}
      </Button>
      <Button onClick={props.onClose}>{t(I18N_KEYS.CONVENTIONS_DIALOG_CANCEL)}</Button>
      <PrimaryButton disabled={props.busy || props.invalid} onClick={props.onWrite}>
        {t(props.busy ? I18N_KEYS.CONVENTIONS_DIALOG_SAVING : I18N_KEYS.CONVENTIONS_DIALOG_SAVE)}
      </PrimaryButton>
    </div>
  );
}

/** Writes both lists of the literal rule and closes the dialog if that worked. */
async function writeLists(
  props: { project: number; rule: RuleSetting; onClose: () => void },
  setBusy: (busy: boolean) => void,
  ...[numbers, strings]: Parameters<Write>
): Promise<void> {
  setBusy(true);
  const done = await saveRuleChanges(props.project, [
    {
      id: props.rule.id,
      enabled: props.rule.enabled,
      allowed_numbers: numbers,
      allowed_strings: strings,
    },
  ]);
  setBusy(false);
  if (done) props.onClose();
}

/** The frame of the dialog: the modal box that closes on Escape and keeps the focus. */
function Frame(props: { onClose: () => void; children: JSX.Element }) {
  let dialog: HTMLDivElement | undefined;
  useDialog(
    () => props.onClose(),
    () => dialog,
  );
  return (
    <Modal
      labelledBy={LITERALS_DIALOG_TITLE_ID}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      {props.children}
    </Modal>
  );
}

/** What the dialog shows: the lists of the project and the standard ones. */
interface Lists {
  numbers: readonly string[];
  strings: readonly string[];
  defaultNumbers: readonly string[];
  defaultStrings: readonly string[];
}

/** Whether the project keeps the standard lists. */
function isStandard(lists: Lists): boolean {
  return (
    sameEntries(lists.numbers, lists.defaultNumbers) &&
    sameEntries(lists.strings, lists.defaultStrings)
  );
}

/** The dialog that changes the numbers and texts `CHK-101` allows (ADR 0246): one entry per line,
 * saved into the table `[conventions]` of the project file like the limits. */
export function LiteralsDialog(
  props: Lists & { project: number; rule: RuleSetting; onClose: () => void },
) {
  const [numbers, setNumbers] = createSignal(props.numbers.join(ENTRY_SEPARATOR));
  const [strings, setStrings] = createSignal(fieldTexts(props.strings));
  const [busy, setBusy] = createSignal(false);
  const numberEntries = () => entriesOf(numbers()).map((entry) => entry.trim());
  const bad = () => badNumbers(numberEntries());
  clearRuleSaveFailure();
  return (
    <Frame onClose={props.onClose}>
      <Head rule={props.rule} />
      <div class={styles.body}>
        <Fields
          rule={props.rule}
          numbers={numbers()}
          strings={strings()}
          bad={bad()}
          onNumbers={setNumbers}
          onStrings={setStrings}
        />
      </div>
      <Foot
        isDefault={isStandard(props)}
        busy={busy()}
        invalid={bad().length > 0}
        onClose={props.onClose}
        onReset={() =>
          void writeLists(props, setBusy, [...props.defaultNumbers], [...props.defaultStrings])
        }
        onWrite={() => void writeLists(props, setBusy, numberEntries(), textsOfField(strings()))}
      />
    </Frame>
  );
}
