import { createSignal, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { TabBar, type TabItem } from "../../shared/ui/TabBar";
import { cx } from "../../shared/ui/cx";
import type { Failure } from "../explorer/failure";
import { ConflictDialog } from "./ConflictDialog";
import {
  EDIT_TAB,
  EDIT_TAB_PREFIX,
  EMPTY_DRAFT,
  NAME_HINTS,
  SAVE,
  SCOPE_KIND,
  SCOPE_KINDS,
  type EditTab,
} from "./consts";
import { MarkdownView } from "./MarkdownView";
import { Problem } from "./Problem";
import { backToReading, newSectionScope, showSaved } from "./state";
import { saveInstruction } from "./store";
import type { Conflict, Draft, Instruction } from "./types";
import styles from "./Instructions.module.css";

/** The draft that the editor starts with: the section as it is, or an empty one. */
export function startDraft(base: Instruction | null): Draft {
  const scope = newSectionScope();
  if (base === null) {
    return scope === null
      ? { ...EMPTY_DRAFT }
      : { ...EMPTY_DRAFT, scopeKind: scope.kind, scopeName: scope.name };
  }
  return {
    title: base.title,
    text: base.text ?? "",
    reason: "",
    scopeKind: base.scope.kind,
    scopeName: base.scope.name,
  };
}

/** Whether a draft can be saved: it has a title, and a scope that names a place has its name. */
export function complete(draft: Draft): boolean {
  const named = draft.scopeKind === SCOPE_KIND.project || draft.scopeName.trim() !== "";
  return draft.title.trim() !== "" && named;
}

/** The choice of what the section applies to: the kind as buttons, then the name. */
function ScopeFields(props: { draft: Draft; change: (part: Partial<Draft>) => void }) {
  return (
    <div class={styles.field}>
      <span class={styles.fieldLabel}>{t(I18N_KEYS.INSTR_FIELD_SCOPE)}</span>
      <div class={styles.scopeRow}>
        <div class={styles.segments} role="group" aria-label={t(I18N_KEYS.INSTR_FIELD_SCOPE)}>
          <For each={SCOPE_KINDS}>
            {(kind) => (
              <button
                type="button"
                class={cx(styles.segment, props.draft.scopeKind === kind.id && styles.on)}
                aria-pressed={props.draft.scopeKind === kind.id}
                onClick={() => props.change({ scopeKind: kind.id, scopeName: "" })}
              >
                {t(kind.label)}
              </button>
            )}
          </For>
        </div>
        <Show when={NAME_HINTS[props.draft.scopeKind]}>
          {(hint) => (
            <input
              type="text"
              class={styles.input}
              aria-label={t(I18N_KEYS.INSTR_FIELD_NAME)}
              placeholder={t(hint())}
              value={props.draft.scopeName}
              onInput={(event) => props.change({ scopeName: event.currentTarget.value })}
            />
          )}
        </Show>
      </div>
    </div>
  );
}

/** The preview of the text, drawn from its Markdown. */
function Preview(props: { text: string }) {
  return (
    <div class={styles.preview}>
      <Show
        when={props.text.trim() !== ""}
        fallback={<p class={styles.note}>{t(I18N_KEYS.INSTR_PREVIEW_EMPTY)}</p>}
      >
        <MarkdownView text={props.text} />
      </Show>
    </div>
  );
}

/** The two tabs of the text: the Markdown source and the preview drawn from it. */
function TextFields(props: { draft: Draft; change: (part: Partial<Draft>) => void }) {
  const [tab, setTab] = createSignal<EditTab>(EDIT_TAB.write);
  const tabs: TabItem<EditTab>[] = [
    { id: EDIT_TAB.write, label: t(I18N_KEYS.INSTR_TAB_WRITE) },
    { id: EDIT_TAB.preview, label: t(I18N_KEYS.INSTR_TAB_PREVIEW) },
  ];
  return (
    <div class={styles.field}>
      <div class={styles.tabsRow}>
        <TabBar
          tabs={tabs}
          current={tab()}
          idPrefix={EDIT_TAB_PREFIX}
          label={t(I18N_KEYS.INSTR_TABS_LABEL)}
          onSelect={setTab}
        />
        <span class={styles.hint}>{t(I18N_KEYS.INSTR_MARKDOWN_HINT)}</span>
      </div>
      <Show when={tab() === EDIT_TAB.write} fallback={<Preview text={props.draft.text} />}>
        <textarea
          class={styles.textarea}
          aria-label={t(I18N_KEYS.INSTR_FIELD_TEXT)}
          spellcheck={false}
          value={props.draft.text}
          onInput={(event) => props.change({ text: event.currentTarget.value })}
        />
      </Show>
    </div>
  );
}

/** The fields of the form: title, scope, text and the reason of the change. */
export function Fields(props: { draft: Draft; change: (part: Partial<Draft>) => void }) {
  return (
    <>
      <label class={styles.field}>
        <span class={styles.fieldLabel}>{t(I18N_KEYS.INSTR_FIELD_TITLE)}</span>
        <input
          type="text"
          class={styles.input}
          value={props.draft.title}
          onInput={(event) => props.change({ title: event.currentTarget.value })}
        />
      </label>
      <ScopeFields draft={props.draft} change={props.change} />
      <TextFields draft={props.draft} change={props.change} />
      <label class={styles.field}>
        <span class={styles.fieldLabel}>{t(I18N_KEYS.INSTR_FIELD_REASON)}</span>
        <input
          type="text"
          class={styles.input}
          value={props.draft.reason}
          onInput={(event) => props.change({ reason: event.currentTarget.value })}
        />
      </label>
    </>
  );
}

/** The state of saving: the draft, whether a save runs, its failure and the open conflict. */
export function createSaving(project: () => number, initial: Draft) {
  const [draft, setDraft] = createSignal<Draft>(initial);
  const [saving, setSaving] = createSignal(false);
  const [failure, setFailure] = createSignal<Failure | null>(null);
  const [conflict, setConflict] = createSignal<Conflict | null>(null);
  const save = async (base: Instruction | null) => {
    setSaving(true);
    setFailure(null);
    const result = await saveInstruction(project(), draft(), base);
    setSaving(false);
    if (result.kind === SAVE.saved) {
      showSaved(result.instruction);
    } else if (result.kind === SAVE.conflict) {
      setConflict(result.conflict);
    } else {
      setConflict(null);
      setFailure(result.failure);
    }
  };
  const change = (part: Partial<Draft>) => setDraft((now) => ({ ...now, ...part }));
  const dirty = () =>
    (Object.keys(initial) as (keyof Draft)[]).some((key) => draft()[key] !== initial[key]);
  const reset = () => {
    setDraft(initial);
    setFailure(null);
  };
  return { draft, change, saving, failure, conflict, setConflict, save, dirty, reset };
}

/** The state of saving that the editor and the popup share. */
export type Saving = ReturnType<typeof createSaving>;

/** The conflict dialog of a save, if one is open (mock 57 b). */
export function ConflictHost(props: { state: Saving }) {
  return (
    <Show when={props.state.conflict()}>
      {(open) => (
        <ConflictDialog
          conflict={open()}
          busy={props.state.saving()}
          onCancel={() => props.state.setConflict(null)}
          onTake={() => {
            props.state.setConflict(null);
            showSaved(open().theirs);
          }}
          onKeep={() => void props.state.save(open().theirs)}
        />
      )}
    </Show>
  );
}

/** The editor of a section (mock 56 d): the text is Markdown with a preview, and saving replaces
 * the text. A save against a revision that is not the current one opens the conflict dialog (mock
 * 57 b): the draft stays in the editor until the person decides, so nothing is lost. */
export function Editor(props: { project: number; base: Instruction | null }) {
  const state = createSaving(() => props.project, startDraft(props.base));
  return (
    <section class={styles.editor}>
      <h1>{props.base === null ? t(I18N_KEYS.INSTR_NEW_TITLE) : t(I18N_KEYS.INSTR_EDIT_TITLE)}</h1>
      <div class={styles.form}>
        <Fields draft={state.draft()} change={state.change} />
        <Show when={state.failure()}>{(failed) => <Problem failure={failed()} />}</Show>
        <div class={styles.actions}>
          <button type="button" class={styles.secondary} onClick={backToReading}>
            {t(I18N_KEYS.INSTR_DISCARD)}
          </button>
          <button
            type="button"
            class={styles.primary}
            disabled={state.saving() || !complete(state.draft())}
            onClick={() => void state.save(props.base)}
          >
            {state.saving() ? t(I18N_KEYS.INSTR_SAVING) : t(I18N_KEYS.INSTR_SAVE)}
          </button>
        </div>
      </div>
      <p class={styles.note}>{t(I18N_KEYS.INSTR_EDIT_NOTE)}</p>
      <ConflictHost state={state} />
    </section>
  );
}
