// explorer-jump: the quick search opens every hit in the explorer
import { createMemo, For, Match, onCleanup, onMount, Show, Switch } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { activeProject } from "../../shared/project/active";
import { cx } from "../../shared/ui/cx";
import { ICON_SEARCH } from "../../shared/ui/consts";
import { Icon } from "../../shared/ui/Icon";
import { ROW_HEIGHT_PX } from "../explorer/consts";
import { openInEditor } from "../explorer/editor";
import { graphIsOffered, showInGraph } from "../graph/show";
import { KindBadge } from "../explorer/KindBadge";
import { useWindow } from "../explorer/useWindow";
import { BareButton } from "../../shared/ui/Button";
import { UI_COMMANDS } from "./commands";
import {
  ANSWER_LETTER,
  COMMAND_LETTER,
  DIALOG,
  FILE_LETTER,
  FILTER,
  type Filter,
  GROUP_TITLE,
  INPUT_ID,
  LIST_ID,
  OPTION_ID_PREFIX,
  PREFIX_OF,
  ROLE,
  TRUE,
} from "./consts";
import { AnswerChips, Snippet } from "./Answer";
import { buildEntries, listRows, type Entry, type ListRow } from "./entries";
import { nextChip, onSearchKey, type SearchKeyActions } from "./keys";
import { filterOffered, offeredChips } from "./offered";
import { parseQuery, splitMatch } from "./parse";
import { Preview } from "./Preview";
import {
  choose,
  chosen,
  closeSearch,
  filterUsable,
  openAnswer,
  openFile,
  openHit,
  pickChip,
  pickHit,
  searchChip,
  searchFailed,
  searchHits,
  searchMs,
  searchOpen,
  searchPick,
  searchAnswers,
  searchEntries,
  searchFiles,
  searchScanned,
  searchText,
  typeSearch,
} from "./search";
import styles from "./QuickSearch.module.css";

export function activate(entry: Entry): void {
  if (searchPick() !== null) {
    if (entry.hit) {
      pickHit(entry.hit);
    }
  } else if (entry.hit) {
    openHit(entry.hit);
  } else if (entry.file) {
    openFile(entry.file);
  } else if (entry.answer) {
    openAnswer(entry.answer);
  } else {
    closeSearch();
    entry.command?.run();
  }
}

/** Copies the name of an entry; `false` if there is nothing to copy it with. */
function copyName(entry: Entry): boolean {
  if (!entry.hit || typeof navigator.clipboard === "undefined") {
    return false;
  }
  void navigator.clipboard.writeText(entry.hit.qualified_name);
  return true;
}

/** `Alt+Enter`: opens the declaration of the chosen hit in the editor and closes the search. */
function openInEditorFrom(entry: Entry): void {
  const project = activeProject();
  if (entry.hit && project !== null) {
    closeSearch();
    void openInEditor(project, entry.hit.id);
  }
}

/** `Ctrl+Enter`: shows the layer of the chosen hit on the dependency map and closes the search. */
function showInGraphFrom(entry: Entry): void {
  const project = activeProject();
  if (entry.hit && project !== null && graphIsOffered()) {
    closeSearch();
    void showInGraph(project, entry.hit.id);
  }
}

const ACTIONS: SearchKeyActions = {
  close: closeSearch,
  choose,
  activate,
  chip: (step) =>
    pickChip(
      nextChip(searchChip(), step, (filter) => filterOffered(filter) && filterUsable(filter)),
    ),
  copy: copyName,
  editor: openInEditorFrom,
  graph: showInGraphFrom,
};

/** The grey text at the right of a line: the qualified name of a symbol, the size of a file, and
 * the project when it is not the open one (`@`). */
function contextOf(entry: Entry): string {
  const owner = entry.hit ?? entry.file;
  const own = owner === null || owner.project === activeProject();
  const what = entry.hit
    ? entry.hit.qualified_name
    : entry.file
      ? t(I18N_KEYS.PALETTE_FILE_LINES, { count: entry.file.loc })
      : "";
  return own || owner === null ? what : `${owner.project_name} · ${what}`;
}

/** The letter of the badge of an entry that is no symbol. */
function letterOf(entry: Entry): string {
  if (entry.answer) {
    return ANSWER_LETTER;
  }
  return entry.file ? FILE_LETTER : COMMAND_LETTER;
}

export function Row(props: { row: ListRow; text: string }) {
  return (
    <Show
      when={props.row.entry}
      fallback={<div class={styles.header}>{t(GROUP_TITLE[props.row.group])}</div>}
    >
      {(entry) => <Option entry={entry()} index={props.row.index} text={props.text} />}
    </Show>
  );
}

function Option(props: { entry: Entry; index: number; text: string }) {
  const parts = () => splitMatch(props.entry.label, props.text);
  return (
    <div
      id={`${OPTION_ID_PREFIX}${props.index}`}
      role={ROLE.option}
      class={cx(styles.option, chosen() === props.index && styles.chosen)}
      aria-selected={chosen() === props.index ? TRUE : undefined}
      onClick={() => activate(props.entry)}
      onMouseMove={() => choose(props.index)}
    >
      <Show
        when={props.entry.hit}
        fallback={<span class={styles.letter}>{letterOf(props.entry)}</span>}
      >
        {(hit) => <KindBadge kind={hit().kind} />}
      </Show>
      <span class={styles.label}>
        {parts().pre}
        <mark>{parts().hit}</mark>
        {parts().post}
      </span>
      <Show when={props.entry.answer}>{(answer) => <AnswerChips answer={answer()} />}</Show>
      <span class={styles.context}>
        <Show when={props.entry.answer} fallback={contextOf(props.entry)}>
          {(answer) => <Snippet text={answer().snippet} />}
        </Show>
      </span>
    </div>
  );
}

function Chips() {
  return (
    <div class={styles.chips}>
      <For each={offeredChips()}>
        {(chip) => (
          <BareButton
            tabIndex={-1}
            class={cx(styles.chip, searchChip() === chip.filter && styles.on)}
            aria-pressed={searchChip() === chip.filter}
            disabled={!filterUsable(chip.filter)}
            title={
              filterUsable(chip.filter) ? undefined : t(I18N_KEYS.PALETTE_EXPLANATIONS_NEEDS_RIGHT)
            }
            onClick={() => pickChip(chip.filter)}
          >
            <Show when={chip.prefix}>
              {(prefix) => <span class={styles.prefix}>{prefix()}</span>}
            </Show>
            {t(chip.label)}
          </BareButton>
        )}
      </For>
    </div>
  );
}

/** What the list says while it has no entries. */
export function Note(props: { empty: boolean }) {
  return (
    <p class={styles.note}>
      <Switch>
        <Match when={activeProject() === null}>{t(I18N_KEYS.PALETTE_NO_PROJECT)}</Match>
        <Match when={searchFailed()}>{t(I18N_KEYS.PALETTE_FAILED)}</Match>
        <Match when={!searchScanned()}>{t(I18N_KEYS.PALETTE_NOT_SCANNED)}</Match>
        <Match when={props.empty}>{t(I18N_KEYS.PALETTE_START, PREFIX_OF)}</Match>
        <Match when={true}>{t(I18N_KEYS.PALETTE_EMPTY)}</Match>
      </Switch>
    </p>
  );
}

function Results(props: { rows: ListRow[]; chosenRow: number; text: string; empty: boolean }) {
  const view = useWindow(
    () => props.rows,
    () => props.chosenRow,
  );
  return (
    <div class={styles.results}>
      <Show when={props.rows.length === 0}>
        <Note empty={props.empty} />
      </Show>
      <div
        id={LIST_ID}
        ref={view.attach}
        class={styles.list}
        role={ROLE.listbox}
        aria-label={t(I18N_KEYS.PALETTE_RESULTS_LABEL)}
        onScroll={view.onScroll}
      >
        <div class={styles.window} style={{ height: `${view.total()}px` }}>
          <For each={view.visible()}>
            {(place) => (
              <div class={styles.place} style={{ top: `${place.index * ROW_HEIGHT_PX}px` }}>
                <Row row={place.item} text={props.text} />
              </div>
            )}
          </For>
        </div>
      </div>
    </div>
  );
}

/** The input with the hit count; the keys of the overlay are handled here. */
function SearchInput(props: { entries: Entry[]; current: Entry | null }) {
  let input: HTMLInputElement | undefined;
  onMount(() => input?.focus());
  const selecting = () => input?.selectionStart !== input?.selectionEnd;
  return (
    <div class={styles.top}>
      <span class={styles.lens}>
        <Icon name={ICON_SEARCH} />
      </span>
      <input
        id={INPUT_ID}
        ref={input}
        class={styles.input}
        role={ROLE.combobox}
        aria-expanded={TRUE}
        aria-controls={LIST_ID}
        aria-activedescendant={
          props.current === null ? undefined : `${OPTION_ID_PREFIX}${chosen()}`
        }
        placeholder={t(I18N_KEYS.APP_SEARCH_PLACEHOLDER)}
        aria-label={t(I18N_KEYS.PALETTE_PLACEHOLDER)}
        value={searchText()}
        spellcheck={false}
        autocomplete="off"
        onInput={(event) => typeSearch(event.currentTarget.value)}
        onKeyDown={(event) => onSearchKey(event, props.entries, chosen(), ACTIONS, selecting())}
      />
      <Show when={searchMs() !== null}>
        <span class={styles.count}>
          {t(I18N_KEYS.PALETTE_RESULT_COUNT, { count: props.entries.length, ms: searchMs() ?? 0 })}
        </span>
      </Show>
      <kbd class={styles.key}>{t(I18N_KEYS.PALETTE_KEY_CLOSE)}</kbd>
    </div>
  );
}

function Footer() {
  return (
    <div class={styles.footer}>
      <span>
        <kbd class={styles.key}>{t(I18N_KEYS.PALETTE_KEY_UP)}</kbd>{" "}
        <kbd class={styles.key}>{t(I18N_KEYS.PALETTE_KEY_DOWN)}</kbd>{" "}
        {t(I18N_KEYS.PALETTE_HINT_SELECT)}
      </span>
      <span>
        <kbd class={styles.key}>{t(I18N_KEYS.PALETTE_KEY_TAB)}</kbd>{" "}
        {t(I18N_KEYS.PALETTE_HINT_FILTER)}
      </span>
      <span>{t(I18N_KEYS.PALETTE_HINT_FUZZY)}</span>
      <Show when={searchEntries() !== null}>
        <span class={styles.entries}>
          {t(I18N_KEYS.PALETTE_INDEX_SIZE, {
            count: new Intl.NumberFormat(currentLanguage()).format(searchEntries() ?? 0),
          })}
        </span>
      </Show>
    </div>
  );
}

/** The entries the list shows: for a search that picks a symbol only the symbols of the open
 * project, no files and no commands. */
export function createEntries(parsed: () => { filter: Filter; text: string }) {
  const picking = () => searchPick() !== null;
  return createMemo(() =>
    buildEntries(
      picking() ? searchHits().filter((hit) => hit.project === activeProject()) : searchHits(),
      picking() ? [] : searchFiles(),
      picking() ? [] : UI_COMMANDS,
      parsed(),
      searchAnswers(),
    ),
  );
}

/** What the preview shows for the chosen entry. */
function previewOf(entry: Entry | null) {
  return { hit: entry?.hit ?? null, file: entry?.file ?? null, answer: entry?.answer ?? null };
}

function Overlay() {
  const previous = document.activeElement;
  onCleanup(() => previous instanceof HTMLElement && previous.focus());
  const parsed = createMemo(() => parseQuery(searchText(), searchChip()));
  const entries = createEntries(parsed);
  const rows = createMemo(() => listRows(entries()));
  const current = () => entries()[chosen()] ?? null;
  const chosenRow = () => rows().findIndex((row) => row.entry && row.index === chosen());
  return (
    <div
      class={styles.backdrop}
      onMouseDown={(event) => event.target === event.currentTarget && closeSearch()}
    >
      <div
        class={styles.dialog}
        role={DIALOG}
        aria-modal={TRUE}
        aria-label={searchPick()?.title ?? t(I18N_KEYS.PALETTE_TITLE)}
      >
        <Show when={searchPick()}>
          {(request) => <h2 class={styles.pick}>{request().title}</h2>}
        </Show>
        <SearchInput entries={entries()} current={current()} />
        <Chips />
        <div class={styles.body}>
          <Results
            rows={rows()}
            chosenRow={chosenRow()}
            text={parsed().text}
            empty={parsed().text === "" && parsed().filter !== FILTER.commands}
          />
          <Preview {...previewOf(current())} />
        </div>
        <Footer />
      </div>
    </div>
  );
}

/** The quick search (Ctrl+K, blueprint B.4, mock 4): input, filter chips, grouped hits with the
 * match marked, preview and keys. */
export function QuickSearch() {
  return (
    <Show when={searchOpen()}>
      <Overlay />
    </Show>
  );
}
