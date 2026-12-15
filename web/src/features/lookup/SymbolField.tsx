// explorer-jump: the chosen function starts the question; the table of the matches jumps (Tables.tsx)
import { For, Show, createSignal } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ESCAPE_KEY } from "../../shared/keys/consts";
import { cx } from "../../shared/ui/cx";
import { TextInput } from "../../shared/ui/TextInput";
import { KindBadge } from "../explorer/KindBadge";
import { KEY, NONE, ROLE, TRUE } from "../search/consts";
import { moveChoice } from "../search/keys";
import type { Hit } from "../search/types";
import { ICON_SEARCH, SYMBOL_LIST_ID, SYMBOL_OPTION_PREFIX } from "./consts";
import { findSimilar, pickFunction, runningTab, setSymbolText, symbolText } from "./lookup";
import {
  chooseSuggestion,
  chosenSuggestion,
  clearSuggestions,
  suggestedFunctions,
  suggestFunctions,
} from "./symbolSuggest";
import styles from "./LookupScreen.module.css";

/** The list of functions under the field: the short name that was typed is enough. */
function Suggestions(props: { onPick: (hit: Hit) => void }) {
  return (
    <div
      id={SYMBOL_LIST_ID}
      role={ROLE.listbox}
      class={styles.suggest}
      aria-label={t(I18N_KEYS.LOOKUP_SYMBOL_LIST_LABEL)}
      onMouseDown={(event) => event.preventDefault()}
    >
      <For each={suggestedFunctions()}>
        {(hit, index) => (
          <div
            id={`${SYMBOL_OPTION_PREFIX}${index()}`}
            role={ROLE.option}
            class={cx(styles.suggestOption, chosenSuggestion() === index() && styles.suggestChosen)}
            aria-selected={chosenSuggestion() === index() ? TRUE : undefined}
            onClick={() => props.onPick(hit)}
            onMouseMove={() => chooseSuggestion(index())}
          >
            <KindBadge kind={hit.kind} />
            <span class={styles.suggestName}>{hit.name}</span>
            <span class={styles.suggestPath}>{hit.qualified_name}</span>
          </div>
        )}
      </For>
    </div>
  );
}

/** Puts the full name of the chosen function into the field and runs the question. */
function takeFunction(hit: Hit, project: number): void {
  setSymbolText(hit.qualified_name);
  clearSuggestions();
  void findSimilar(project);
}

/** The keys of the field: arrows choose a function of the list, `Enter` takes the chosen one,
 * `Esc` closes the list. */
function suggestKeys(shown: () => boolean, take: (hit: Hit) => void) {
  return (event: KeyboardEvent) => {
    const hits = suggestedFunctions();
    const moved = moveChoice(event.key, chosenSuggestion(), hits.length);
    const hit = hits[chosenSuggestion()];
    if (!shown()) {
      return;
    }
    if (event.key === ESCAPE_KEY) {
      clearSuggestions();
    } else if (moved !== NONE) {
      chooseSuggestion(moved);
    } else if (event.key === KEY.enter && hit !== undefined) {
      take(hit);
    } else {
      return;
    }
    event.preventDefault();
  };
}

/** The name of a function of the project: typing a part of the name lists the functions, as the
 * search of the top bar does, and the chosen one starts the question at once. The button in the
 * field opens the full search of the symbols. */
export function SymbolField(props: { project: number }) {
  const [focused, setFocused] = createSignal(false);
  const shown = () => focused() && suggestedFunctions().length > 0;
  const take = (hit: Hit) => takeFunction(hit, props.project);
  return (
    <div class={styles.symbolWrap}>
      <TextInput
        type="search"
        role={ROLE.combobox}
        aria-expanded={shown()}
        aria-controls={SYMBOL_LIST_ID}
        aria-activedescendant={shown() ? `${SYMBOL_OPTION_PREFIX}${chosenSuggestion()}` : undefined}
        aria-label={t(I18N_KEYS.LOOKUP_SYMBOL_LABEL)}
        placeholder={t(I18N_KEYS.LOOKUP_SYMBOL_PLACEHOLDER)}
        value={symbolText()}
        spellcheck={false}
        onFocus={() => setFocused(true)}
        onBlur={() => setFocused(false)}
        onKeyDown={suggestKeys(shown, take)}
        onInput={(event) => {
          setSymbolText(event.currentTarget.value);
          void suggestFunctions(event.currentTarget.value);
        }}
        action={{
          icon: ICON_SEARCH,
          label: t(I18N_KEYS.LOOKUP_SYMBOL_PICK),
          title: t(I18N_KEYS.LOOKUP_SYMBOL_PICK_TITLE),
          disabled: runningTab() !== null,
          onClick: () => pickFunction(props.project),
        }}
      />
      <Show when={shown()}>
        <Suggestions onPick={take} />
      </Show>
    </div>
  );
}
