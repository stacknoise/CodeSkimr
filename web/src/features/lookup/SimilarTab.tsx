import { createEffect, For, Show } from "solid-js";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { languageName } from "../projects/format";
import { projects } from "../projects/projects";
import { Button, PrimaryButton } from "../../shared/ui/Button";
import { Select } from "../../shared/ui/Select";
import { LOOKUP_TAB, SIMILAR_MODE, SNIPPET_ROWS, type SimilarMode } from "./consts";
import {
  findSimilar,
  outcomeFor,
  pickFunction,
  runningTab,
  setSimilarMode,
  setSnippetLanguage,
  setSnippetText,
  setSymbolText,
  similarMode,
  similarOutcome,
  snippetLanguage,
  snippetText,
  symbolText,
} from "./lookup";
import { CodeInput } from "./CodeInput";
import { Answered, Result } from "./Parts";
import { MatchTable } from "./Tables";
import type { SimilarAnswer } from "./types";
import styles from "./LookupScreen.module.css";
import { TextInput } from "../../shared/ui/TextInput";

const MODES: readonly { id: SimilarMode; label: MessageKey }[] = [
  { id: SIMILAR_MODE.snippet, label: I18N_KEYS.LOOKUP_MODE_SNIPPET },
  { id: SIMILAR_MODE.symbol, label: I18N_KEYS.LOOKUP_MODE_SYMBOL },
];

/** The languages the project has, as the ids of the language packs. */
const languagesOf = (project: number): string[] =>
  projects()
    .find((row) => row.id === project)
    ?.languages.map((item) => item.language) ?? [];

/** Why the search cannot be started, `null` if it can. */
function blockedReason(): MessageKey | null {
  if (similarMode() === SIMILAR_MODE.symbol) {
    return symbolText().trim() === "" ? I18N_KEYS.LOOKUP_NEED_SYMBOL : null;
  }
  if (snippetText().trim() === "") return I18N_KEYS.LOOKUP_NEED_SNIPPET;
  return snippetLanguage() === "" ? I18N_KEYS.LOOKUP_NEED_LANGUAGE : null;
}

/** The choice between code that is pasted and a function of the project. */
function ModeChoice() {
  return (
    <ToggleGroup
      label={t(I18N_KEYS.LOOKUP_MODE_LABEL)}
      options={MODES.map((mode) => ({ id: mode.id, text: t(mode.label) }))}
      value={similarMode()}
      onChange={setSimilarMode}
    />
  );
}

/** The choice of the language of the pasted code: the languages of the project, alphabetical. */
function LanguageChoice(props: { project: number }) {
  return (
    <Select
      aria-label={t(I18N_KEYS.LOOKUP_LANGUAGE_LABEL)}
      value={snippetLanguage()}
      onChange={(event) => setSnippetLanguage(event.currentTarget.value)}
    >
      <option value="">{t(I18N_KEYS.LOOKUP_LANGUAGE_CHOOSE)}</option>
      <For each={sortedOptions(languagesOf(props.project), languageName)}>
        {(id) => (
          <option value={id} selected={snippetLanguage() === id}>
            {languageName(id)}
          </option>
        )}
      </For>
    </Select>
  );
}

/** The name of a function of the project: typed, or chosen in the search of the symbols, which
 * then starts the question at once. */
function SymbolField(props: { project: number }) {
  return (
    <>
      <TextInput
        type="search"
        aria-label={t(I18N_KEYS.LOOKUP_SYMBOL_LABEL)}
        placeholder={t(I18N_KEYS.LOOKUP_SYMBOL_PLACEHOLDER)}
        value={symbolText()}
        onInput={(event) => setSymbolText(event.currentTarget.value)}
      />
      <Button disabled={runningTab() !== null} onClick={() => pickFunction(props.project)}>
        {t(I18N_KEYS.LOOKUP_SYMBOL_PICK)}
      </Button>
    </>
  );
}

/** What the search starts from: the pasted code with its language, or the name of a function. */
function Subject(props: { project: number }) {
  return (
    <Show
      when={similarMode() === SIMILAR_MODE.snippet}
      fallback={<SymbolField project={props.project} />}
    >
      <LanguageChoice project={props.project} />
      <CodeInput
        value={snippetText}
        language={snippetLanguage}
        rows={SNIPPET_ROWS}
        label={t(I18N_KEYS.LOOKUP_SNIPPET_LABEL)}
        placeholder={t(I18N_KEYS.LOOKUP_SNIPPET_PLACEHOLDER)}
        onInput={setSnippetText}
      />
    </Show>
  );
}

/** The functions that were found, or the words for none. */
function Found(props: { project: number; answer: SimilarAnswer }) {
  return (
    <Answered
      snapshot={props.answer.snapshot}
      notice={props.answer.notice}
      summary={t(I18N_KEYS.LOOKUP_SIMILAR_RESULT, {
        count: props.answer.matches.length,
        min: props.answer.min_similarity_percent,
      })}
    >
      <Show
        when={props.answer.matches.length > 0}
        fallback={
          <p class={styles.note}>
            {t(I18N_KEYS.LOOKUP_SIMILAR_NONE, { min: props.answer.min_similarity_percent })}
          </p>
        }
      >
        <MatchTable project={props.project} rows={props.answer.matches} />
      </Show>
    </Answered>
  );
}

/** The tab "Similar code": functions of the project that resemble a piece of code or a function. */
export function SimilarTab(props: { project: number }) {
  // A language that the project does not have is dropped when the project changes.
  createEffect(() => {
    if (!languagesOf(props.project).includes(snippetLanguage())) setSnippetLanguage("");
  });
  const busy = () => runningTab() !== null;
  return (
    <>
      <div class={styles.column}>
        <ModeChoice />
        <Subject project={props.project} />
        <div class={styles.row}>
          <PrimaryButton
            disabled={busy() || blockedReason() !== null}
            title={
              blockedReason() === null ? undefined : t(blockedReason() ?? I18N_KEYS.LOOKUP_FIND)
            }
            onClick={() => void findSimilar(props.project)}
          >
            {t(
              runningTab() === LOOKUP_TAB.similar
                ? I18N_KEYS.LOOKUP_FINDING
                : I18N_KEYS.LOOKUP_FIND,
            )}
          </PrimaryButton>
        </div>
      </div>
      <Result outcome={outcomeFor(similarOutcome(), props.project)}>
        {(answer) => <Found project={props.project} answer={answer} />}
      </Result>
    </>
  );
}
