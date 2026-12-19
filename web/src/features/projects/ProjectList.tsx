import { createSignal, For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { latestRun } from "../scan/run";
import { scanRuns } from "../scan/events";
import { percent } from "../scan/run";
import { PERCENT_SIGN, PROGRESS_MAX, PROGRESS_MIN, STATE } from "../scan/consts";
import { BareButton, PrimaryButton } from "../../shared/ui/Button";
import { DisclosureButton } from "../../shared/ui/DisclosureButton";
import { Pill } from "../../shared/ui/Pill";
import { PART_SEPARATOR } from "./consts";
import { ago, count, languageShares } from "./format";
import { projectsScanning } from "./projects";
import { removingNow } from "./removing";
import { stateOf } from "./state";
import type { ProjectRow } from "./types";
import { groups } from "./groups";
import { arrange, subCount, type ListEntry } from "./groupList";
import styles from "./ProjectList.module.css";
import { TextInput } from "../../shared/ui/TextInput";

/** The line under the name: the main language and when the project was last scanned. */
function line(row: ProjectRow): string {
  const main = languageShares(row.languages)[0]?.name;
  const when =
    row.scan === null
      ? t(I18N_KEYS.PROJECTS_NEVER)
      : ago(row.scan.created, Date.now(), currentLanguage());
  return [main, when].filter((part) => part !== undefined).join(PART_SEPARATOR);
}

/** The thin bar of a project whose scan runs; it says nothing before the first report. */
function Mini(props: { row: ProjectRow }) {
  const run = () => latestRun(scanRuns(), props.row.id);
  return (
    <Show when={run()?.state === STATE.running ? run() : undefined}>
      {(current) => (
        <div
          class={styles.mini}
          role="progressbar"
          aria-label={t(I18N_KEYS.PROJECTS_LIST_PROGRESS, { name: props.row.name })}
          aria-valuemin={PROGRESS_MIN}
          aria-valuemax={PROGRESS_MAX}
          aria-valuenow={percent(current())}
        >
          <div class={styles.fill} style={{ width: percent(current()) + PERCENT_SIGN }} />
        </div>
      )}
    </Show>
  );
}

/** The line of a main project: how many sub projects it holds. */
function mainLine(subs: number): string {
  return t(I18N_KEYS.PROJECTS_LIST_SUBS, { count: subs });
}

/** The arrow that folds the sub projects of a main project away and back. */
function Fold(props: { row: ProjectRow; open: boolean; onToggle: (id: number) => void }) {
  return (
    <DisclosureButton
      open={props.open}
      title={t(props.open ? I18N_KEYS.PROJECTS_LIST_FOLD : I18N_KEYS.PROJECTS_LIST_UNFOLD, {
        name: props.row.name,
      })}
      classes={{ button: styles.fold ?? "", open: styles.foldOpen ?? "" }}
      onToggle={() => props.onToggle(props.row.id)}
    />
  );
}

/** The dot, the name and the line of an entry, and the label of a main project. */
function Label(props: { entry: ListEntry }) {
  const row = () => props.entry.row;
  const state = () => stateOf(row(), projectsScanning().has(row().id));
  const second = () => {
    if (removingNow(row())) {
      return state().text;
    }
    return props.entry.subs === null ? line(row()) : mainLine(props.entry.subs);
  };
  return (
    <>
      <span
        class={cx(styles.dot, styles[state().tone])}
        role="img"
        aria-label={state().text}
        title={state().text}
      />
      <span class={styles.text}>
        <span class={styles.name}>{row().name}</span>
        <span class={styles.line}>{second()}</span>
        <Mini row={row()} />
      </span>
      <Show when={props.entry.subs !== null}>
        <Pill compact>{t(I18N_KEYS.PROJECTS_MAIN_LABEL)}</Pill>
      </Show>
    </>
  );
}

/** One project of the list: a dot for the state (with its words for a screen reader), the name and
 * one line. A main project has an arrow and the label "Main project", a sub project stands one
 * level in. A project that is being removed cannot be chosen. */
function Item(props: {
  entry: ListEntry;
  selected: boolean;
  open: boolean;
  onSelect: (id: number) => void;
  onOpen: (id: number) => void;
  onToggle: (id: number) => void;
}) {
  const row = () => props.entry.row;
  return (
    <li class={cx(props.entry.depth > 0 && styles.sub)}>
      <Show when={props.entry.subs !== null}>
        <Fold row={row()} open={props.open} onToggle={props.onToggle} />
      </Show>
      <BareButton
        class={cx(styles.item, props.selected && styles.selected)}
        aria-current={props.selected}
        aria-label={t(I18N_KEYS.PROJECTS_OPEN, { name: row().name })}
        disabled={removingNow(row())}
        onClick={() => props.onSelect(row().id)}
        onDblClick={() => props.onOpen(row().id)}
      >
        <Label entry={props.entry} />
      </BareButton>
    </li>
  );
}

/** Props of the list. */
export interface ProjectListProps {
  rows: ProjectRow[];
  selected: number | null;
  onSelect: (id: number) => void;
  /** A double click opens the project in the explorer. */
  onOpen: (id: number) => void;
  onNew: () => void;
}

/** The head of the list: the title and the button "New". */
function Head(props: { onNew: () => void }) {
  return (
    <div class={styles.head}>
      <h1>{t(I18N_KEYS.PROJECTS_TITLE)}</h1>
      <PrimaryButton small onClick={props.onNew}>
        {t(I18N_KEYS.PROJECTS_NEW_SHORT)}
      </PrimaryButton>
    </div>
  );
}

/** The field that narrows the list by name. */
function Filter(props: { value: string; onType: (value: string) => void }) {
  return (
    <TextInput
      type="search"
      aria-label={t(I18N_KEYS.PROJECTS_FILTER_LABEL)}
      placeholder={t(I18N_KEYS.PROJECTS_FILTER_PLACEHOLDER)}
      value={props.value}
      onInput={(event) => props.onType(event.currentTarget.value)}
      spellcheck={false}
    />
  );
}

/** The folded main projects of the list; they stay folded while the screen is open. */
function useFolds() {
  const [closed, setClosed] = createSignal<ReadonlySet<number>>(new Set());
  const toggle = (id: number) =>
    setClosed((all) => {
      const next = new Set(all);
      if (!next.delete(id)) {
        next.add(id);
      }
      return next;
    });
  return { closed, toggle };
}

/** The foot of the list: how many projects there are, and how many of them are sub projects. */
function Foot(props: { rows: ProjectRow[] }) {
  const types = () => props.rows.reduce((sum, row) => sum + row.types, 0);
  const subs = () => subCount(groups());
  return (
    <p class={styles.foot}>
      {subs() === 0
        ? t(I18N_KEYS.PROJECTS_SUMMARY, {
            projects: props.rows.length,
            types: count(types(), currentLanguage()),
          })
        : t(I18N_KEYS.PROJECTS_SUMMARY_SUBS, { projects: props.rows.length, subs: subs() })}
    </p>
  );
}

/** The narrow list of the projects screen (mock 23, mock 108 B): the button "New", a filter and
 * one entry per project; a main project holds its sub projects one level in. */
export function ProjectList(props: ProjectListProps) {
  const [filter, setFilter] = createSignal("");
  const folds = useFolds();
  const shown = () => arrange(props.rows, groups(), { filter: filter(), closed: folds.closed() });
  return (
    <nav class={styles.list} aria-label={t(I18N_KEYS.PROJECTS_LIST_LABEL)}>
      <Head onNew={props.onNew} />
      <Filter value={filter()} onType={setFilter} />
      <ul class={styles.items}>
        <For each={shown()}>
          {(entry) => (
            <Item
              entry={entry}
              selected={props.selected === entry.row.id}
              open={!folds.closed().has(entry.row.id)}
              onSelect={props.onSelect}
              onOpen={props.onOpen}
              onToggle={folds.toggle}
            />
          )}
        </For>
      </ul>
      <Show when={shown().length === 0}>
        <p class={styles.none}>{t(I18N_KEYS.PROJECTS_FILTER_NONE)}</p>
      </Show>
      <Foot rows={props.rows} />
    </nav>
  );
}
