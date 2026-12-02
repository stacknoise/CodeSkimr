import { createEffect, createSignal, on, onCleanup, Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { useKeydown } from "../../shared/keys/keydown";
import { useLayer } from "../../shared/keys/layers";
import { Modal } from "../../shared/ui/Modal";
import { useDialogFocus } from "../../shared/ui/dialogFocus";
import {
  CLOSE_KEY,
  LIMIT_DIALOG_TITLE_ID,
  LIMIT_MIN,
  LIMIT_STEP,
  PREVIEW_DELAY_MS,
  WHOLE_NUMBER,
} from "./consts";
import { meaningOf, limitText, nameOf } from "./ruleTexts";
import {
  clearRuleSaveFailure,
  previewLimit,
  ruleSaveFailed,
  saveRuleChanges,
} from "./ruleSettings";
import type { LimitPreview, RuleSetting } from "./types";
import styles from "./RuleLimitDialog.module.css";

/** The number in the field, `null` if it is not a whole number in the range of the rule. */
function parsed(text: string, rule: RuleSetting): number | null {
  const value = WHOLE_NUMBER.test(text.trim()) ? Number(text.trim()) : Number.NaN;
  return value >= LIMIT_MIN && value <= rule.max ? value : null;
}

/** The sentence about what the files give with `limit`, from the counts the server answered. */
function sentenceOf(out: LimitPreview, limit: number): string {
  const key =
    out.then > out.now
      ? I18N_KEYS.CONVENTIONS_DIALOG_MORE
      : out.then < out.now
        ? I18N_KEYS.CONVENTIONS_DIALOG_LESS
        : I18N_KEYS.CONVENTIONS_DIALOG_SAME;
  return t(key, { value: limit, then: out.then, now: out.now, diff: Math.abs(out.then - out.now) });
}

/** The answer of the preview in words: the sentence, or the reason it could not be made. */
function answerText(out: LimitPreview | { failure: ErrorCode | null }, limit: number): string {
  if (!("failure" in out)) return sentenceOf(out, limit);
  return out.failure === null
    ? t(I18N_KEYS.CONVENTIONS_DIALOG_PREVIEW_FAILED)
    : errorText(out.failure);
}

/** What the files would give with the typed limit, as a sentence; `null` while there is nothing
 * to say, `undefined` while it is being worked out. */
function usePreview(project: number, rule: RuleSetting, value: () => number | null) {
  const [text, setText] = createSignal<string | null | undefined>(null);
  createEffect(
    on(value, (limit) => {
      if (limit === null || limit === rule.value) {
        setText(null);
        return;
      }
      setText(undefined);
      const timer = setTimeout(
        () =>
          void previewLimit(project, rule.id, limit).then((out) => setText(answerText(out, limit))),
        PREVIEW_DELAY_MS,
      );
      onCleanup(() => clearTimeout(timer));
    }),
  );
  return text;
}

/** The field of the limit with a button on each side. */
function Stepper(props: {
  rule: RuleSetting;
  text: string;
  value: number | null;
  onText: (text: string) => void;
}) {
  const nudge = (step: number) =>
    props.onText(String((props.value ?? props.rule.value ?? LIMIT_MIN) + step));
  return (
    <span class={styles.stepper}>
      <button
        type="button"
        class={styles.step}
        aria-label="−"
        disabled={(props.value ?? LIMIT_MIN) <= LIMIT_MIN}
        onClick={() => nudge(-LIMIT_STEP)}
      >
        −
      </button>
      <input
        class={styles.input}
        inputmode="numeric"
        aria-invalid={props.value === null}
        value={props.text}
        onInput={(event) => props.onText(event.currentTarget.value)}
      />
      <button
        type="button"
        class={styles.step}
        aria-label="+"
        disabled={(props.value ?? props.rule.max) >= props.rule.max}
        onClick={() => nudge(LIMIT_STEP)}
      >
        +
      </button>
    </span>
  );
}

/** The stepper of the limit with its label and the default next to it. */
function LimitField(props: {
  rule: RuleSetting;
  text: string;
  value: number | null;
  onText: (text: string) => void;
}) {
  return (
    <div class={styles.row}>
      <span class={styles.label}>{t(I18N_KEYS.CONVENTIONS_DIALOG_LIMIT)}</span>
      <Stepper {...props} />
      <span class={styles.hint}>
        {t(I18N_KEYS.CONVENTIONS_DIALOG_DEFAULT, {
          default: limitText(props.rule, props.rule.default),
        })}
      </span>
    </div>
  );
}

/** What is said under the field: a limit out of range, the preview and a failed save. */
function Notices(props: {
  rule: RuleSetting;
  value: number | null;
  preview: string | null | undefined;
}) {
  return (
    <>
      <Show when={props.value === null}>
        <p class={`${styles.hint} ${styles.invalid}`} role="alert">
          {t(I18N_KEYS.CONVENTIONS_DIALOG_RANGE, { max: props.rule.max })}
        </p>
      </Show>
      <Show when={props.preview !== null}>
        <p class={styles.preview} role="status">
          {props.preview ?? t(I18N_KEYS.CONVENTIONS_DIALOG_CHECKING)}
        </p>
      </Show>
      <Show when={ruleSaveFailed() !== undefined}>
        <p class={styles.error} role="alert">
          {ruleSaveFailed() === null
            ? t(I18N_KEYS.CONVENTIONS_RULES_SAVE_FAILED)
            : errorText(ruleSaveFailed() as NonNullable<ReturnType<typeof ruleSaveFailed>>)}
        </p>
      </Show>
    </>
  );
}

/** What a button of the foot writes: a new limit, or the way back to the default. */
interface Write {
  value?: number;
  reset?: boolean;
}

/** The buttons: back to the default, cancel and save. */
function Foot(props: {
  rule: RuleSetting;
  value: number | null;
  busy: boolean;
  onClose: () => void;
  onWrite: (change: Write) => void;
}) {
  return (
    <div class={styles.foot}>
      <span class={styles.promise}>{t(I18N_KEYS.CONVENTIONS_DIALOG_PROMISE)}</span>
      <button
        type="button"
        class={styles.secondary}
        disabled={props.busy || props.rule.value === props.rule.default}
        onClick={() => props.onWrite({ reset: true })}
      >
        {t(I18N_KEYS.CONVENTIONS_DIALOG_RESET)}
      </button>
      <button type="button" class={styles.secondary} onClick={props.onClose}>
        {t(I18N_KEYS.CONVENTIONS_DIALOG_CANCEL)}
      </button>
      <button
        type="button"
        class={styles.primary}
        disabled={props.busy || props.value === null || props.value === props.rule.value}
        onClick={() => props.value !== null && props.onWrite({ value: props.value })}
      >
        {t(props.busy ? I18N_KEYS.CONVENTIONS_DIALOG_SAVING : I18N_KEYS.CONVENTIONS_DIALOG_SAVE)}
      </button>
    </div>
  );
}

/** The title of the dialog, which names it for screen readers. */
function Title(props: { rule: RuleSetting }) {
  return (
    <h2 id={LIMIT_DIALOG_TITLE_ID} class={styles.title}>
      {t(I18N_KEYS.CONVENTIONS_DIALOG_TITLE, { rule: nameOf(props.rule) })}
    </h2>
  );
}

/** Writes the change of the rule and closes the dialog if that worked. */
async function writeRule(
  props: { project: number; rule: RuleSetting; onClose: () => void },
  setBusy: (busy: boolean) => void,
  change: Write,
): Promise<void> {
  setBusy(true);
  const done = await saveRuleChanges(props.project, [
    { id: props.rule.id, enabled: props.rule.enabled, ...change },
  ]);
  setBusy(false);
  if (done) props.onClose();
}

/** The dialog that changes the limit of one rule (mock 55, variant A, ADR 0134): what the rule
 * checks, the limit with the default, and what the files would give with the typed limit. */
export function RuleLimitDialog(props: {
  project: number;
  rule: RuleSetting;
  onClose: () => void;
}) {
  let dialog: HTMLDivElement | undefined;
  const [text, setText] = createSignal(String(props.rule.value ?? LIMIT_MIN));
  const [busy, setBusy] = createSignal(false);
  const value = () => parsed(text(), props.rule);
  const preview = usePreview(props.project, props.rule, value);
  useLayer(() => true);
  useKeydown((event) => event.key === CLOSE_KEY && props.onClose());
  useDialogFocus(() => dialog);
  clearRuleSaveFailure();
  const write = (change: Write) => writeRule(props, setBusy, change);
  return (
    <Modal
      labelledBy={LIMIT_DIALOG_TITLE_ID}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <Title rule={props.rule} />
      <div class={styles.body}>
        <p class={styles.explain}>{meaningOf(props.rule.id)}</p>
        <LimitField rule={props.rule} text={text()} value={value()} onText={setText} />
        <Notices rule={props.rule} value={value()} preview={preview()} />
      </div>
      <Foot
        rule={props.rule}
        value={value()}
        busy={busy()}
        onClose={props.onClose}
        onWrite={write}
      />
    </Modal>
  );
}
