import { createEffect, createMemo, createSignal, For, on, onCleanup, Show } from "solid-js";
import { Portal } from "solid-js/web";
import { errorText, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { useKeydown } from "../../shared/keys/keydown";
import { useLayer } from "../../shared/keys/layers";
import { useDialogFocus } from "../../shared/ui/dialogFocus";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { LANGUAGE_NAMES } from "../projects/consts";
import { languageName } from "../projects/format";
import styles from "../rules/RuleDialog.module.css";
import { bridgesData, inputFor, previewBridges, saveBridges, saveFailed } from "./bridges";
import {
  CLOSE_KEY,
  DEFAULT_KIND,
  DIALOG_TITLE_ID,
  GLOB_ROWS,
  KINDS,
  NO_LANGUAGE,
  PREVIEW_DELAY_MS,
} from "./consts";
import { type BridgeDialog, closeDialog } from "./dialog";
import { changed, inputOf, languageOf, ruleValid, sideOf, textOf } from "./edit";
import type { BridgesOut, RuleInput, SideOut } from "./types";

/** A labelled text field of the dialog. */
function Field(props: { label: string; value: string; onInput: (value: string) => void }) {
  return (
    <label class={styles.fld}>
      <span class={styles.label}>{props.label}</span>
      <input
        class={styles.input}
        type="text"
        value={props.value}
        spellcheck={false}
        onInput={(event) => props.onInput(event.currentTarget.value)}
      />
    </label>
  );
}

/** A labelled field for a list of globs, one per line. */
function GlobField(props: { label: string; value: string; onInput: (value: string) => void }) {
  return (
    <label class={styles.fld}>
      <span class={styles.label}>{props.label}</span>
      <textarea
        class={styles.input}
        rows={GLOB_ROWS}
        spellcheck={false}
        value={props.value}
        onInput={(event) => props.onInput(event.currentTarget.value)}
      />
    </label>
  );
}

/** The dropdown of the languages, in alphabetical order after the choice "any". */
function LanguageSelect(props: { value: string; onChange: (value: string) => void }) {
  const languages = () => sortedOptions(Object.keys(LANGUAGE_NAMES), languageName);
  return (
    <label class={styles.fld}>
      <span class={styles.label}>{t(I18N_KEYS.BRIDGES_FIELD_LANGUAGE)}</span>
      <select
        class={styles.input}
        value={props.value}
        onChange={(event) => props.onChange(event.currentTarget.value)}
      >
        <option value={NO_LANGUAGE}>{t(I18N_KEYS.BRIDGES_ANY_LANGUAGE)}</option>
        <For each={languages()}>{(id) => <option value={id}>{languageName(id)}</option>}</For>
      </select>
    </label>
  );
}

/** The fields of one side: the language and the two lists of globs. */
function SideFields(props: { title: string; start: SideOut; onChange: (side: SideOut) => void }) {
  const [language, setLanguage] = createSignal(languageOf(props.start));
  const [paths, setPaths] = createSignal(textOf(props.start.paths));
  const [symbols, setSymbols] = createSignal(textOf(props.start.symbols));
  createEffect(() => props.onChange(sideOf(language(), paths(), symbols())));
  return (
    <fieldset class={styles.fld}>
      <legend class={styles.label}>{props.title}</legend>
      <LanguageSelect value={language()} onChange={setLanguage} />
      <GlobField label={t(I18N_KEYS.BRIDGES_FIELD_PATHS)} value={paths()} onInput={setPaths} />
      <GlobField
        label={t(I18N_KEYS.BRIDGES_FIELD_SYMBOLS)}
        value={symbols()}
        onInput={setSymbols}
      />
    </fieldset>
  );
}

/** The rule being typed: one signal per field, and the rule they make. */
function useDraft(start: RuleInput | null) {
  const [name, setName] = createSignal(start?.name ?? "");
  const [kind, setKind] = createSignal(start?.kind ?? DEFAULT_KIND);
  const [contract, setContract] = createSignal(start?.contract ?? "");
  const [reason, setReason] = createSignal(start?.reason ?? "");
  const [provider, setProvider] = createSignal<SideOut>(start?.provider ?? {});
  const [consumer, setConsumer] = createSignal<SideOut>(start?.consumer ?? {});
  const rule = createMemo((): RuleInput => {
    const typed: RuleInput = {
      name: name().trim(),
      kind: kind(),
      contract: contract().trim(),
      provider: provider(),
      consumer: consumer(),
    };
    return reason().trim() === "" ? typed : { ...typed, reason: reason().trim() };
  });
  return {
    name,
    setName,
    kind,
    setKind,
    contract,
    setContract,
    reason,
    setReason,
    setProvider,
    setConsumer,
    rule,
  };
}

/** The dropdown of the kinds of contract, in alphabetical order. */
function KindSelect(props: { value: string; onChange: (value: string) => void }) {
  const kinds = () => sortedOptions(KINDS, (kind) => t(kind.label));
  return (
    <label class={styles.fld}>
      <span class={styles.label}>{t(I18N_KEYS.BRIDGES_FIELD_KIND)}</span>
      <select
        class={styles.input}
        value={props.value}
        onChange={(event) => props.onChange(event.currentTarget.value)}
      >
        <For each={kinds()}>{(kind) => <option value={kind.id}>{t(kind.label)}</option>}</For>
      </select>
    </label>
  );
}

/** The text fields of a rule: name, kind, contract, the two sides and the reason. */
function Fields(props: { start: RuleInput | null; draft: ReturnType<typeof useDraft> }) {
  const draft = () => props.draft;
  return (
    <>
      <Field
        label={t(I18N_KEYS.BRIDGES_FIELD_NAME)}
        value={draft().name()}
        onInput={draft().setName}
      />
      <KindSelect value={draft().kind()} onChange={draft().setKind} />
      <Field
        label={t(I18N_KEYS.BRIDGES_FIELD_CONTRACT)}
        value={draft().contract()}
        onInput={draft().setContract}
      />
      <div class={styles.two}>
        <SideFields
          title={t(I18N_KEYS.BRIDGES_PROVIDER)}
          start={props.start?.provider ?? {}}
          onChange={draft().setProvider}
        />
        <SideFields
          title={t(I18N_KEYS.BRIDGES_CONSUMER)}
          start={props.start?.consumer ?? {}}
          onChange={draft().setConsumer}
        />
      </div>
      <Field
        label={t(I18N_KEYS.BRIDGES_FIELD_REASON)}
        value={draft().reason()}
        onInput={draft().setReason}
      />
    </>
  );
}

/** The text of the preview for the rule `name` in the answer. */
function previewText(answer: BridgesOut | null, name: string): string {
  const rule = answer?.rules.find((candidate) => candidate.name === name);
  if (answer === null || rule === undefined) {
    return t(I18N_KEYS.BRIDGES_PREVIEW_INVALID);
  }
  if (!answer.scanned) {
    return t(I18N_KEYS.BRIDGES_PREVIEW_UNSCANNED);
  }
  const key = rule.code === null ? I18N_KEYS.BRIDGES_PREVIEW_LINKS : I18N_KEYS.BRIDGES_PREVIEW_WIDE;
  return t(key, { count: rule.links, limit: answer.max_links });
}

/** Asks for the preview of the rules as typed a moment after the last change. */
function usePreview(project: number, rules: () => RuleInput[] | null, name: () => string) {
  const [text, setText] = createSignal(t(I18N_KEYS.BRIDGES_PREVIEW_CHECKING));
  createEffect(
    on(rules, (list) => {
      const input = list === null ? null : inputFor(project, list);
      if (input === null) {
        setText(t(I18N_KEYS.BRIDGES_PREVIEW_INVALID));
        return;
      }
      setText(t(I18N_KEYS.BRIDGES_PREVIEW_CHECKING));
      const timer = setTimeout(
        () => void previewBridges(input).then((out) => setText(previewText(out, name()))),
        PREVIEW_DELAY_MS,
      );
      onCleanup(() => clearTimeout(timer));
    }),
  );
  return text;
}

/** The failure of the last save, with its code. */
function SaveFailure() {
  return (
    <Show when={saveFailed() !== undefined}>
      <p class={styles.error} role="alert">
        {saveFailed() === null
          ? t(I18N_KEYS.BRIDGES_SAVE_FAILED)
          : errorText(saveFailed() as NonNullable<ReturnType<typeof saveFailed>>)}
      </p>
    </Show>
  );
}

/** The buttons: cancel and save (or delete). Save is off while the rule is not valid. */
function Foot(props: { remove: boolean; project: number; rules: () => RuleInput[] | null }) {
  const [busy, setBusy] = createSignal(false);
  const save = async () => {
    const list = props.rules();
    const input = list === null ? null : inputFor(props.project, list);
    if (input !== null) {
      setBusy(true);
      if (await saveBridges(input)) {
        closeDialog();
      }
      setBusy(false);
    }
  };
  return (
    <div class={styles.foot}>
      <span class={styles.promise}>{t(I18N_KEYS.BRIDGES_PROMISE)}</span>
      <button type="button" class={styles.secondary} onClick={closeDialog}>
        {t(I18N_KEYS.BRIDGES_CANCEL)}
      </button>
      <button
        type="button"
        class={styles.primary}
        disabled={busy() || props.rules() === null}
        title={props.rules() === null ? t(I18N_KEYS.BRIDGES_SAVE_OFF) : undefined}
        onClick={save}
      >
        {t(props.remove ? I18N_KEYS.BRIDGES_DELETE_CONFIRM : I18N_KEYS.BRIDGES_SAVE)}
      </button>
    </div>
  );
}

/** Whether both sides of the rule name a language. A suggestion names none, so the user chooses
 * them before it is saved as a rule. */
function named(rule: RuleInput): boolean {
  return languageOf(rule.provider) !== NO_LANGUAGE && languageOf(rule.consumer) !== NO_LANGUAGE;
}

/** The title of the dialog for what it does. */
function titleOf(target: BridgeDialog, name: string): string {
  if (target.remove) {
    return t(I18N_KEYS.BRIDGES_DIALOG_DELETE, { name });
  }
  return t(target.index === null ? I18N_KEYS.BRIDGES_DIALOG_NEW : I18N_KEYS.BRIDGES_DIALOG_EDIT, {
    name,
  });
}

/** The body of the dialog: the form and its preview, or the question for a delete. */
function Body(props: {
  target: BridgeDialog;
  start: RuleInput | null;
  draft: ReturnType<typeof useDraft>;
  preview: string;
}) {
  return (
    <div class={styles.body}>
      <Show
        when={!props.target.remove}
        fallback={<p>{t(I18N_KEYS.BRIDGES_DELETE_TEXT, { name: props.start?.name ?? "" })}</p>}
      >
        <Fields start={props.start} draft={props.draft} />
        <p class={styles.preview} role="status">
          {props.preview}
        </p>
      </Show>
      <SaveFailure />
    </div>
  );
}

/** The modal dialog that changes or deletes one rule of the project file (mock 52, ADR 0126). The
 * preview says what the rule as typed would link. Esc closes it. */
export function RuleDialog(props: { project: number; target: BridgeDialog }) {
  let dialog: HTMLDivElement | undefined;
  const all = () => (bridgesData()?.rules ?? []).map(inputOf);
  const at = props.target.index;
  const start = props.target.draft ?? (at === null ? null : (all()[at] ?? null));
  const draft = useDraft(start);
  const rules = createMemo((): RuleInput[] | null => {
    if (props.target.remove) {
      return changed(all(), at, null);
    }
    const others = all().filter((_, index) => index !== at);
    const accepted = props.target.draft !== null && !named(draft.rule());
    return ruleValid(draft.rule(), others) && !accepted ? changed(all(), at, draft.rule()) : null;
  });
  const preview = usePreview(props.project, rules, () => draft.rule().name);
  useLayer(() => true);
  useKeydown((event) => event.key === CLOSE_KEY && closeDialog());
  useDialogFocus(() => dialog);
  return (
    <Portal>
      <div class={styles.scrim} onClick={closeDialog} />
      <div
        ref={dialog}
        class={styles.dialog}
        role="dialog"
        aria-modal="true"
        aria-labelledby={DIALOG_TITLE_ID}
      >
        <h2 id={DIALOG_TITLE_ID} class={styles.title}>
          {titleOf(props.target, start?.name ?? "")}
        </h2>
        <Body target={props.target} start={start} draft={draft} preview={preview()} />
        <Foot remove={props.target.remove} project={props.project} rules={rules} />
      </div>
    </Portal>
  );
}
