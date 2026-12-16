import { createMemo, createSignal, For, onMount, Show, type JSX } from "solid-js";
import { TEXT_SPACE } from "../../shared/ui/consts";
import type { ErrorCode } from "../../shared/api/error-codes.generated";
import { errorText, t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { Modal } from "../../shared/ui/Modal";
import { Select } from "../../shared/ui/Select";
import { TabBar } from "../../shared/ui/TabBar";
import { useDialog } from "../../shared/ui/dialogFocus";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { createBaselineEdit, entryKey, stateOf, type BaselineEdit } from "./baselineEntries";
import { baselineSpec } from "./BaselineEntriesTable";
import { EntriesTable } from "./EntriesShared";
import { heldSpec } from "./HeldEntriesTable";
import { createHeldEdit, heldKey, heldState, type HeldEdit } from "./heldEntries";
import type { Failure } from "../explorer/failure";
import {
  ENTRIES_TAB,
  ENTRIES_TAB_PREFIX,
  ENTRIES_TITLE_ID,
  ENTRY_KEY_SEPARATOR,
  ENTRY_STATE,
  RULE_ALL,
  type EntriesTab,
  type EntryState,
} from "./consts";
import type { BaselineEntry, ConventionsOut } from "./types";
import styles from "./BaselineEntries.module.css";
import { TextInput } from "../../shared/ui/TextInput";

const STATES: readonly [EntryState, MessageKey][] = [
  [ENTRY_STATE.all, I18N_KEYS.CONVENTIONS_ENTRIES_STATE_ALL],
  [ENTRY_STATE.done, I18N_KEYS.CONVENTIONS_ENTRIES_STATE_DONE],
  [ENTRY_STATE.open, I18N_KEYS.CONVENTIONS_ENTRIES_STATE_OPEN],
];

/** The two tabs: the conventions and the rules of the architecture, each with its number. */
function Tabs(props: {
  tab: EntriesTab;
  onTab: (tab: EntriesTab) => void;
  counts: Record<EntriesTab, number>;
}) {
  return (
    <TabBar
      idPrefix={ENTRIES_TAB_PREFIX}
      current={props.tab}
      onSelect={props.onTab}
      tabs={[
        {
          id: ENTRIES_TAB.conventions,
          label: t(I18N_KEYS.CONVENTIONS_ENTRIES_TAB_CONVENTIONS),
          count: props.counts.conventions,
        },
        {
          id: ENTRIES_TAB.rules,
          label: t(I18N_KEYS.CONVENTIONS_ENTRIES_TAB_RULES),
          count: props.counts.rules,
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
function Filters(props: { filters: Filter; placeholder: MessageKey }) {
  return (
    <div class={styles.filters} role="search">
      <RuleChoice
        rules={props.filters.rules()}
        rule={props.filters.rule()}
        onRule={props.filters.setRule}
      />
      <StateChoice state={props.filters.state()} onState={props.filters.setState} />
      <TextInput
        type="search"
        placeholder={t(props.placeholder)}
        aria-label={t(props.placeholder)}
        value={props.filters.text()}
        onInput={(event) => props.filters.setText(event.currentTarget.value)}
      />
    </div>
  );
}

/** The filters over a list of entries and the entries that pass them. */
function createFilters<Entry>(
  entries: () => readonly Entry[],
  of: {
    rule: (entry: Entry) => string;
    text: (entry: Entry) => string;
    state: (e: Entry) => EntryState;
  },
) {
  const [rule, setRule] = createSignal(RULE_ALL);
  const [state, setState] = createSignal<EntryState>(ENTRY_STATE.all);
  const [text, setText] = createSignal("");
  const rows = createMemo(() =>
    entries().filter(
      (entry) =>
        (state() === ENTRY_STATE.all || state() === of.state(entry)) &&
        (rule() === RULE_ALL || rule() === of.rule(entry)) &&
        of.text(entry).toLowerCase().includes(text().trim().toLowerCase()),
    ),
  );
  const rules = createMemo(() => [...new Set(entries().map(of.rule))]);
  return { rule, setRule, state, setState, text, setText, rows, rules };
}
/** What the filter row needs of the filters. */
interface Filter {
  rules: () => readonly string[];
  rule: () => string;
  setRule: (value: string) => void;
  state: () => EntryState;
  setState: (value: EntryState) => void;
  text: () => string;
  setText: (value: string) => void;
}

/** What saving does, as the foot of the dialog says it. */
function SaveSummary(props: { removed: number; noted: number }) {
  return (
    <span class={props.removed > 0 ? styles.warn : styles.promise} role="status">
      <Show
        when={props.removed + props.noted > 0}
        fallback={t(I18N_KEYS.CONVENTIONS_ENTRIES_NOTHING)}
      >
        {[
          props.removed > 0
            ? t(I18N_KEYS.CONVENTIONS_ENTRIES_PENDING, { count: props.removed })
            : "",
          props.noted > 0
            ? t(I18N_KEYS.CONVENTIONS_ENTRIES_NOTES_CHANGED, { count: props.noted })
            : "",
        ]
          .filter((text) => text !== "")
          .join(TEXT_SPACE)}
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

/** The text that stands where a table would be: loading, or why there is no row. */
function Nothing(props: { loaded: boolean; none: boolean; empty: MessageKey }) {
  const key = (): MessageKey =>
    !props.loaded
      ? I18N_KEYS.CONVENTIONS_ENTRIES_LOADING
      : props.none
        ? props.empty
        : I18N_KEYS.CONVENTIONS_FILTER_NONE;
  return <p class={styles.hint}>{t(key())}</p>;
}

/** The button that marks every done entry for removal; off, with the reason, if none is done. */
function MarkDone(props: { disabled: boolean; count: number; onMark: () => void }) {
  return (
    <Button
      disabled={props.count === 0 || props.disabled}
      title={t(
        props.count === 0
          ? I18N_KEYS.CONVENTIONS_ENTRIES_MARK_DONE_NONE
          : I18N_KEYS.CONVENTIONS_ENTRIES_MARK_DONE_HINT,
      )}
      onClick={props.onMark}
    >
      {t(I18N_KEYS.CONVENTIONS_ENTRIES_MARK_DONE, { count: props.count })}
    </Button>
  );
}

/** What one tab needs besides its table: how its entries load and what is done. */
interface PanelState {
  filters: Filter & { rows: () => readonly unknown[] };
  placeholder: MessageKey;
  empty: MessageKey;
  loaded: boolean;
  total: number;
  failure: Failure | null;
  doneCount: number;
  busy: boolean;
  onMark: () => void;
}

/** A tab: filters and the button for the done entries over the table that `children` is. */
function Panel(props: { state: PanelState; children: JSX.Element }) {
  const state = () => props.state;
  return (
    <>
      <div class={styles.tools}>
        <Filters filters={state().filters} placeholder={state().placeholder} />
        <MarkDone disabled={state().busy} count={state().doneCount} onMark={state().onMark} />
      </div>
      <div class={styles.body}>
        <Show when={state().failure}>
          {(failure) => (
            <Failed code={failure().code} general={I18N_KEYS.CONVENTIONS_ENTRIES_FAILED} />
          )}
        </Show>
        <Show
          when={state().loaded && state().filters.rows().length > 0}
          fallback={
            <Nothing loaded={state().loaded} none={state().total === 0} empty={state().empty} />
          }
        >
          {props.children}
        </Show>
      </div>
    </>
  );
}

/** The tab of the conventions. */
function ConventionsPanel(props: { project: number; edit: BaselineEdit }) {
  const filters = createFilters(props.edit.entries, {
    rule: (entry) => entry.rule,
    text: (entry) => [entry.symbol, entry.path, entry.note].join(ENTRY_KEY_SEPARATOR),
    state: (entry) => stateOf(entry),
  });
  const done = createMemo(() =>
    props.edit.entries().filter((entry) => stateOf(entry) === ENTRY_STATE.done),
  );
  const state = (): PanelState => ({
    filters,
    placeholder: I18N_KEYS.CONVENTIONS_ENTRIES_SEARCH,
    empty: I18N_KEYS.CONVENTIONS_ENTRIES_EMPTY,
    loaded: props.edit.loaded(),
    total: props.edit.entries().length,
    failure: props.edit.failure(),
    doneCount: done().length,
    busy: props.edit.busy(),
    onMark: () =>
      props.edit.setRemovedAll(
        new Set([...props.edit.removed(), ...done().map((entry) => entryKey(entry))]),
      ),
  });
  return (
    <Panel state={state()}>
      <EntriesTable
        spec={baselineSpec}
        project={props.project}
        edit={props.edit}
        rows={filters.rows()}
        saving={props.edit.busy()}
      />
    </Panel>
  );
}

/** The tab of the conventions; without a check of the conventions there is nothing to compare the
 * entries with (the dialog is also opened from the screen "Rules"), so a hint stands in its place. */
function ConventionsTab(props: {
  project: number;
  answer: ConventionsOut | null;
  edit: BaselineEdit;
}) {
  return (
    <Show
      when={props.answer !== null}
      fallback={
        <div class={styles.body}>
          <p class={styles.hint}>{t(I18N_KEYS.CONVENTIONS_ENTRIES_NEEDS_CHECK)}</p>
        </div>
      }
    >
      <ConventionsPanel project={props.project} edit={props.edit} />
    </Show>
  );
}

/** The tab of the rules: the same, over the held violations of the architecture rules. */
function RulesPanel(props: { project: number; edit: HeldEdit }) {
  const filters = createFilters(props.edit.entries, {
    rule: (entry) => entry.rule,
    text: (entry) => [entry.rule, entry.from, entry.to].join(ENTRY_KEY_SEPARATOR),
    state: heldState,
  });
  const done = createMemo(() => props.edit.entries().filter((entry) => entry.done));
  const state = (): PanelState => ({
    filters,
    placeholder: I18N_KEYS.CONVENTIONS_ENTRIES_HELD_SEARCH,
    empty: I18N_KEYS.CONVENTIONS_ENTRIES_HELD_EMPTY,
    loaded: props.edit.loaded(),
    total: props.edit.entries().length,
    failure: props.edit.failure(),
    doneCount: done().length,
    busy: false,
    onMark: () =>
      props.edit.setRemovedAll(
        new Set([...props.edit.removed(), ...done().map((entry) => heldKey(entry))]),
      ),
  });
  return (
    <Panel state={state()}>
      <EntriesTable
        spec={heldSpec}
        project={props.project}
        edit={props.edit}
        rows={filters.rows()}
        saving={false}
      />
    </Panel>
  );
}

/** The head of the dialog: title, the hint about the repository and the tabs. */
function Head(props: { tab: EntriesTab; onTab: (tab: EntriesTab) => void; edits: Edits }) {
  const counts = () => ({
    conventions: props.edits.conventions.entries().length,
    rules: props.edits.rules.entries().length,
  });
  return (
    <div class={styles.head}>
      <h2 id={ENTRIES_TITLE_ID} class={styles.title}>
        {t(I18N_KEYS.CONVENTIONS_ENTRIES_TITLE)}
      </h2>
      <p class={styles.hint}>
        {t(I18N_KEYS.CONVENTIONS_ENTRIES_INTRO)} {t(I18N_KEYS.CONVENTIONS_ENTRIES_NOTE_PUBLIC)}
      </p>
      <Tabs tab={props.tab} onTab={props.onTab} counts={counts()} />
    </div>
  );
}

/** Both lists of the dialog with what is marked in each. */
interface Edits {
  conventions: BaselineEdit;
  rules: HeldEdit;
}

/** Writes what is marked in both lists; the failure of the first that fails, `null` if all went
 * well. */
async function saveAll(edits: Edits): Promise<Failure | null> {
  const first = await edits.conventions.save();
  return first ?? (await edits.rules.save());
}

/** The foot: what saving does, the failure of the last attempt, and the buttons. */
function Foot(props: { edits: Edits; onClose: () => void }) {
  const [busy, setBusy] = createSignal(false);
  const [failure, setFailure] = createSignal<Failure | null>(null);
  const removed = () => props.edits.conventions.removed().size + props.edits.rules.removed().size;
  const noted = () => props.edits.conventions.changedNotes().length;
  const save = async () => {
    setBusy(true);
    setFailure(await saveAll(props.edits));
    setBusy(false);
    if (failure() === null) props.onClose();
  };
  return (
    <div class={styles.foot}>
      <SaveSummary removed={removed()} noted={noted()} />
      <Show when={failure()}>
        {(found) => (
          <Failed code={found().code} general={I18N_KEYS.CONVENTIONS_ENTRIES_SAVE_FAILED} />
        )}
      </Show>
      <span class={styles.spacer} />
      <Button onClick={props.onClose}>{t(I18N_KEYS.CONVENTIONS_BASELINE_CANCEL)}</Button>
      <PrimaryButton disabled={removed() + noted() === 0 || busy()} onClick={() => void save()}>
        {t(busy() ? I18N_KEYS.CONVENTIONS_ENTRIES_SAVING : I18N_KEYS.CONVENTIONS_ENTRIES_SAVE)}
      </PrimaryButton>
    </div>
  );
}

/** The dialog "View entries" (ADR 0176, mock 75 C): the entries of the baseline of known findings
 * and the held violations of the rules, with filters; removing an entry or changing a note is only
 * marked until "Save" writes the files. */
export function BaselineEntriesDialog(props: {
  project: number;
  answer: ConventionsOut | null;
  tab?: EntriesTab;
  onClose: () => void;
}) {
  let dialog: HTMLDivElement | undefined;
  const edits: Edits = {
    conventions: createBaselineEdit(props.project),
    rules: createHeldEdit(props.project),
  };
  const [tab, setTab] = createSignal<EntriesTab>(props.tab ?? ENTRIES_TAB.conventions);
  useDialog(
    () => props.onClose(),
    () => dialog,
  );
  onMount(() => {
    void edits.conventions.load();
    void edits.rules.load();
  });
  return (
    <Modal
      labelledBy={ENTRIES_TITLE_ID}
      onClose={props.onClose}
      dialogRef={(el) => (dialog = el)}
      boxClass={styles.dialog ?? ""}
      scrimClass={styles.scrim ?? ""}
    >
      <Head tab={tab()} onTab={setTab} edits={edits} />
      <Show
        when={tab() === ENTRIES_TAB.conventions}
        fallback={<RulesPanel project={props.project} edit={edits.rules} />}
      >
        <ConventionsTab project={props.project} answer={props.answer} edit={edits.conventions} />
      </Show>
      <Foot edits={edits} onClose={props.onClose} />
    </Modal>
  );
}
