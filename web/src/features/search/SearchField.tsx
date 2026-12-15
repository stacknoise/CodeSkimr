import { createMemo, For, onCleanup, onMount, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ESCAPE_KEY } from "../../shared/keys/consts";
import { Button } from "../../shared/ui/Button";
import { ICON_SEARCH, ICON_SIZE_MEDIUM } from "../../shared/ui/consts";
import { Icon } from "../../shared/ui/Icon";
import {
  FILTER,
  GROUP,
  FIELD_ID,
  KEY,
  NONE,
  OPTION_ID_PREFIX,
  ROLE,
  SUGGEST_LIMIT,
  SUGGEST_LIST_ID,
  TRUE,
} from "./consts";
import { listRows, type Entry, type ListRow } from "./entries";
import { moveChoice } from "./keys";
import { parseQuery } from "./parse";
import { activate, createEntries, Note, Row } from "./QuickSearch";
import {
  choose,
  chosen,
  openAdvancedSearch,
  registerSearchField,
  searchChip,
  searchOpen,
  searchSuggestOpen,
  searchText,
  setSearchSuggest,
  typeInField,
} from "./search";
import styles from "./SearchField.module.css";

/** The entries the list under the field shows: types, members and commands, a few of them. Files
 * and explanations belong to the advanced search, unless a prefix asks for them. */
function suggestions(all: () => Entry[], filter: () => string, text: () => string): () => Entry[] {
  return createMemo(() =>
    (text() === "" ? [] : all())
      .filter(
        (entry) =>
          filter() !== FILTER.all ||
          (entry.group !== GROUP.files && entry.group !== GROUP.explanations),
      )
      .slice(0, SUGGEST_LIMIT),
  );
}

/** The keys of the field: arrows choose, `Enter` opens the chosen entry (without one the advanced
 * search), `Esc` empties the field. */
function fieldKeys(entries: () => Entry[], finish: () => void) {
  return (event: KeyboardEvent) => {
    const moved = moveChoice(event.key, chosen(), entries().length);
    const entry = entries()[chosen()];
    if (event.key === ESCAPE_KEY) {
      finish();
    } else if (moved !== NONE) {
      choose(moved);
    } else if (event.key === KEY.enter && entry !== undefined) {
      activate(entry);
      finish();
    } else if (event.key === KEY.enter) {
      openAdvancedSearch();
    } else {
      return;
    }
    event.preventDefault();
  };
}

/** The list under the field with the button "Advanced search" below it. */
function Suggestions(props: { rows: ListRow[]; text: string; empty: boolean }) {
  return (
    <div class={styles.drop} onMouseDown={(event) => event.preventDefault()}>
      <div id={SUGGEST_LIST_ID} role={ROLE.listbox} aria-label={t(I18N_KEYS.PALETTE_RESULTS_LABEL)}>
        <For each={props.rows}>{(row) => <Row row={row} text={props.text} />}</For>
      </div>
      <Show when={props.empty}>
        <Note empty={false} />
      </Show>
      <div class={styles.foot}>
        <Button onClick={openAdvancedSearch}>{t(I18N_KEYS.APP_SEARCH_ADVANCED)}</Button>
        <span class={styles.footHint}>{t(I18N_KEYS.APP_SEARCH_ADVANCED_HINT)}</span>
      </div>
    </div>
  );
}

/** The input with the lens and the shortcut; `entries` are the ones the list shows. */
function Field(props: {
  entries: Entry[];
  open: boolean;
  keys: (event: KeyboardEvent) => void;
  setInput: (input: HTMLInputElement) => void;
}) {
  return (
    <label class={styles.search} for={FIELD_ID}>
      <Icon name={ICON_SEARCH} size={ICON_SIZE_MEDIUM} />
      <input
        id={FIELD_ID}
        ref={props.setInput}
        class={styles.input}
        role={ROLE.combobox}
        aria-expanded={props.open}
        aria-controls={SUGGEST_LIST_ID}
        aria-activedescendant={
          props.entries[chosen()] === undefined ? undefined : `${OPTION_ID_PREFIX}${chosen()}`
        }
        aria-label={t(I18N_KEYS.PALETTE_PLACEHOLDER)}
        placeholder={t(I18N_KEYS.APP_SEARCH_PLACEHOLDER)}
        value={searchText()}
        spellcheck={false}
        autocomplete="off"
        onFocus={() => setSearchSuggest(true)}
        onBlur={() => setSearchSuggest(false)}
        onInput={(event) => {
          setSearchSuggest(true);
          typeInField(event.currentTarget.value);
        }}
        onKeyDown={props.keys}
      />
      <kbd>{t(I18N_KEYS.APP_SEARCH_SHORTCUT)}</kbd>
    </label>
  );
}

/** The search field of the top bar (blueprint 15.2): typing lists types, members and commands
 * right under it; the button "Advanced search" opens the overlay with the same text. */
export function SearchField() {
  let input: HTMLInputElement | undefined;
  onMount(() =>
    registerSearchField(() => {
      input?.focus();
      input?.select();
    }),
  );
  onCleanup(() => registerSearchField(null));
  const parsed = createMemo(() => parseQuery(searchText(), searchChip()));
  const entries = suggestions(
    createEntries(parsed),
    () => parsed().filter,
    () => parsed().text,
  );
  const rows = createMemo(() => listRows(entries()));
  const shown = () => searchSuggestOpen() && !searchOpen();
  const finish = () => {
    typeInField("");
    input?.blur();
  };
  return (
    <div class={styles.wrap}>
      <Field
        entries={entries()}
        open={shown()}
        keys={fieldKeys(entries, finish)}
        setInput={(element) => (input = element)}
      />
      <Show when={shown()}>
        <Suggestions
          rows={rows()}
          text={parsed().text}
          empty={parsed().text !== "" && entries().length === 0}
        />
      </Show>
    </div>
  );
}
