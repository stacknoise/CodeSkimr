import { createMemo, createSignal, For, onMount, Show } from "solid-js";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { useKeydown } from "../../shared/keys/keydown";
import { useLayer } from "../../shared/keys/layers";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { Modal } from "../../shared/ui/Modal";
import { Select } from "../../shared/ui/Select";
import { TabBar } from "../../shared/ui/TabBar";
import { useDialogFocus } from "../../shared/ui/dialogFocus";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import {
  createBaselineEdit,
  entryKey,
  passes,
  stateOf,
  type BaselineEdit,
} from "./baselineEntries";
import { EntriesTable } from "./BaselineEntriesTable";
import {
  CLOSE_KEY,
  ENTRIES_TAB,
  ENTRIES_TAB_PREFIX,
  ENTRIES_TITLE_ID,
  ENTRY_STATE,
  RULE_ALL,
  type EntryState,
} from "./consts";
import type { BaselineEntry, ConventionsOut } from "./types";
import styles from "./BaselineEntries.module.css";

const STATES: readonly [EntryState, MessageKey][] = [
  [ENTRY_STATE.all, I18N_KEYS.CONVENTIONS_ENTRIES_STATE_ALL],
  [ENTRY_STATE.done, I18N_KEYS.CONVENTIONS_ENTRIES_STATE_DONE],
  [ENTRY_STATE.open, I18N_KEYS.CONVENTIONS_ENTRIES_STATE_OPEN],
];

/** The two tabs: the conventions, and the rules of the architecture, which come later. */
function Tabs(props: { count: number }) {
  return (
    <TabBar
      idPrefix={ENTRIES_TAB_PREFIX}
      current={ENTRIES_TAB.conventions}
      onSelect={() => undefined}
      tabs={[
        {
          id: ENTRIES_TAB.conventions,
          label: t(I18N_KEYS.CONVENTIONS_ENTRIES_TAB_CONVENTIONS),
          count: props.count,
        },
        {
          id: ENTRIES_TAB.rules,
          label: t(I18N_KEYS.CONVENTIONS_ENTRIES_TAB_RULES),
          off: t(I18N_KEYS.CONVENTIONS_ENTRIES_TAB_RULES_OFF),
        },
      ]}
    />
  );
}

/** The choice of a rule: the rules the entries hold, alphabetical. */
function RuleChoice(props: {
  rules: readonly string[];
  rule: string;
  onRule: (value: string) => void;
}) {
  return (
    <Select
      aria-label={t(I18N_KEYS.CONVENTIONS_FILTER_RULE_LABEL)}
      value={props.rule}
      onChange={(event) => props.onRule(event.currentTarget.value)}
    >
      <option value={RULE_ALL}>{t(I18N_KEYS.CONVENTIONS_FILTER_RULE_ALL)}</option>
      <For each={sortedOptions(props.rules, (code) => code)}>
        {(code) => <option value={code}>{code}</option>}
      </For>
    </Select>
  );
}

/** The choice of a state, alphabetical. */
function StateChoice(props: { state: EntryState; onState: (value: EntryState) => void }) {
  return (
    <Select
      aria-label={t(I18N_KEYS.CONVENTIONS_ENTRIES_STATE_LABEL)}
      value={props.state}
      onChange={(event) => props.onState(event.currentTarget.value as EntryState)}
    >
      <For each={sortedOptions(STATES, ([, key]) => t(key))}>
        {([id, key]) => <option value={id}>{t(key)}</option>}
      </For>
    </Select>
  );
}

/** The filters over the entries: rule, state and a text. */
function Filters(props: { filters: Filter }) {
  return (
    <div class={styles.filters} role="search">
      <RuleChoice
        rules={props.filters.rules()}
        rule={props.filters.rule()}
        onRule={props.filters.setRule}
      />
      <StateChoice state={props.filters.state()} onState={props.filters.setState} />
      <input
        class={styles.search}
        type="search"
        placeholder={t(I18N_KEYS.CONVENTIONS_ENTRIES_SEARCH)}
        aria-label={t(I18N_KEYS.CONVENTIONS_ENTRIES_SEARCH)}
        value={props.filters.text()}
        onInput={(event) => props.filters.setText(event.currentTarget.value)}
      />
    </div>
  );
}

/** The filters and the entries that pass them. */
function createFilters(edit: BaselineEdit, answer: () => ConventionsOut) {
  const [rule, setRule] = createSignal(RULE_ALL);
  const [state, setState] = createSignal<EntryState>(ENTRY_STATE.all);
  const [text, setText] = createSignal("");
  const rows = createMemo(() =>
    edit
      .entries()
      .filter((entry) => passes(entry, state(), rule(), text(), stateOf(answer(), entry))),
  );
  const rules = createMemo(() => [...new Set(edit.entries().map((entry) => entry.rule))]);
  return { rule, setRule, state, setState, text, setText, rows, rules };
}
type Filter = ReturnType<typeof createFilters>;

/** What saving does, as the foot of the dialog says it. */
function SaveSummary(props: { edit: BaselineEdit }) {
  const removed = () => props.edit.removed().size;
  const noted = () => props.edit.changedNotes().length;
  return (
    <span class={removed() > 0 ? styles.warn : styles.promise} role="status">
      <Show when={removed() + noted() > 0} fallback={t(I18N_KEYS.CONVENTIONS_ENTRIES_NOTHING)}>
        {[
          removed() > 0 ? t(I18N_KEYS.CONVENTIONS_ENTRIES_PENDING, { count: removed() }) : "",
          noted() > 0 ? t(I18N_KEYS.CONVENTIONS_ENTRIES_NOTES_CHANGED, { count: noted() }) : "",
        ]
          .filter((text) => text !== "")
          .join(" ")}
      </Show>
    </span>
  );
}

/** The failure of loading or saving, as the text of its code. */
function Failed(props: { code: ErrorCode | null; general: MessageKey }) {
  return (
    <p class={styles.error} role="alert">
      {props.code === null ? t(props.general) : errorText(props.code)}
    </p>
  );
}

/** The dialog "View entries" (ADR 0176, mock 75 C): the entries of the baseline of known findings,
 * with filters; removing an entry or changing a note is only marked until "Save" writes the file. */
export function BaselineEntriesDialog(props: {
  project: number;
  answer: ConventionsOut;
  onClose: () => void;
}) {
  let dialog: HTMLDivElement | undefined;
  const edit = createBaselineEdit(props.project);
  const filters = createFilters(edit, () => props.answer);
  useLayer(() => true);
  useKeydown((event) => event.key === CLOSE_KEY && props.onClose());
  useDialogFocus(() => dialog);
  onMount(() => void edit.load());
  const done = createMemo(() =>
    edit.entries().filter((entry) => stateOf(props.answer, entry) === ENTRY_STATE.done),
  );
  return (
    <Modal
      labelledBy={ENTRIES_TITLE_ID}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <Head count={edit.entries().length} />
      <div class={styles.tools}>
        <Filters filters={filters} />
        <MarkDone edit={edit} done={done()} />
      </div>
      <Body {...props} edit={edit} rows={filters.rows()} />
      <Foot edit={edit} onClose={props.onClose} />
    </Modal>
  );
}

function Head(props: { count: number }) {
  return (
    <div class={styles.head}>
      <h2 id={ENTRIES_TITLE_ID} class={styles.title}>
        {t(I18N_KEYS.CONVENTIONS_ENTRIES_TITLE)}
      </h2>
      <p class={styles.hint}>
        {t(I18N_KEYS.CONVENTIONS_ENTRIES_INTRO)} {t(I18N_KEYS.CONVENTIONS_ENTRIES_NOTE_PUBLIC)}
      </p>
      <Tabs count={props.count} />
    </div>
  );
}

/** The button that marks every done entry for removal; off, with the reason, if none is done. */
function MarkDone(props: { edit: BaselineEdit; done: readonly BaselineEntry[] }) {
  return (
    <Button
      disabled={props.done.length === 0 || props.edit.busy()}
      title={t(
        props.done.length === 0
          ? I18N_KEYS.CONVENTIONS_ENTRIES_MARK_DONE_NONE
          : I18N_KEYS.CONVENTIONS_ENTRIES_MARK_DONE_HINT,
      )}
      onClick={() =>
        props.edit.setRemovedAll(
          new Set([...props.edit.removed(), ...props.done.map((entry) => entryKey(entry))]),
        )
      }
    >
      {t(I18N_KEYS.CONVENTIONS_ENTRIES_MARK_DONE, { count: props.done.length })}
    </Button>
  );
}

/** The text that stands where the table would be: loading, or why there is no row. */
function Nothing(props: { loaded: boolean; none: boolean }) {
  const key = (): MessageKey =>
    !props.loaded
      ? I18N_KEYS.CONVENTIONS_ENTRIES_LOADING
      : props.none
        ? I18N_KEYS.CONVENTIONS_ENTRIES_EMPTY
        : I18N_KEYS.CONVENTIONS_FILTER_NONE;
  return <p class={styles.hint}>{t(key())}</p>;
}

/** The body: the table, or why there is none. */
function Body(props: {
  project: number;
  answer: ConventionsOut;
  edit: BaselineEdit;
  rows: readonly BaselineEntry[];
}) {
  return (
    <div class={styles.body}>
      <Show when={props.edit.failure()}>
        {(failure) => (
          <Failed code={failure().code} general={I18N_KEYS.CONVENTIONS_ENTRIES_FAILED} />
        )}
      </Show>
      <Show
        when={props.edit.loaded() && props.rows.length > 0}
        fallback={<Nothing loaded={props.edit.loaded()} none={props.edit.entries().length === 0} />}
      >
        <EntriesTable
          project={props.project}
          answer={props.answer}
          edit={props.edit}
          rows={props.rows}
          saving={props.edit.busy()}
        />
      </Show>
    </div>
  );
}

/** The foot: what saving does, the failure of the last attempt, and the buttons. */
function Foot(props: { edit: BaselineEdit; onClose: () => void }) {
  const dirty = () => props.edit.removed().size + props.edit.changedNotes().length > 0;
  const save = async () => {
    if (await props.edit.save()) props.onClose();
  };
  return (
    <div class={styles.foot}>
      <SaveSummary edit={props.edit} />
      <Show when={props.edit.saveFailure()}>
        {(failure) => (
          <Failed code={failure().code} general={I18N_KEYS.CONVENTIONS_ENTRIES_SAVE_FAILED} />
        )}
      </Show>
      <span class={styles.spacer} />
      <Button onClick={props.onClose}>{t(I18N_KEYS.CONVENTIONS_BASELINE_CANCEL)}</Button>
      <PrimaryButton disabled={!dirty() || props.edit.busy()} onClick={() => void save()}>
        {t(
          props.edit.busy()
            ? I18N_KEYS.CONVENTIONS_ENTRIES_SAVING
            : I18N_KEYS.CONVENTIONS_ENTRIES_SAVE,
        )}
      </PrimaryButton>
    </div>
  );
}
