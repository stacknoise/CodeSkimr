import { Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { PrimaryButton } from "../../shared/ui/Button";
import {
  constantsOutcome,
  constantsQuery,
  findConstants,
  outcomeFor,
  runningTab,
  setConstantsQuery,
} from "./lookup";
import { LOOKUP_TAB } from "./consts";
import { Answered, Result } from "./Parts";
import { ConstantTable, KeyTable } from "./Tables";
import type { ConstantsAnswer } from "./types";
import styles from "./LookupScreen.module.css";
import { TextInput } from "../../shared/ui/TextInput";

/** The constants and the keys that were found, with what an empty list means. */
function Found(props: { project: number; answer: ConstantsAnswer }) {
  return (
    <Answered
      snapshot={props.answer.snapshot}
      notice={props.answer.notice}
      summary={t(I18N_KEYS.LOOKUP_CONSTANTS_RESULT, {
        constants: props.answer.constants.length,
        keys: props.answer.keys.length,
      })}
    >
      <h2 class={styles.heading}>{t(I18N_KEYS.LOOKUP_CONSTANTS_HEADING)}</h2>
      <Show
        when={props.answer.constants.length > 0}
        fallback={<p class={styles.note}>{t(I18N_KEYS.LOOKUP_CONSTANTS_NONE)}</p>}
      >
        <ConstantTable project={props.project} rows={props.answer.constants} />
      </Show>
      <h2 class={styles.heading}>{t(I18N_KEYS.LOOKUP_KEYS_HEADING)}</h2>
      <Show
        when={props.answer.keys_searched}
        fallback={<p class={styles.note}>{t(I18N_KEYS.LOOKUP_KEYS_NOT_SEARCHED)}</p>}
      >
        <Show
          when={props.answer.keys.length > 0}
          fallback={<p class={styles.note}>{t(I18N_KEYS.LOOKUP_KEYS_NONE)}</p>}
        >
          <KeyTable rows={props.answer.keys} />
        </Show>
      </Show>
    </Answered>
  );
}

/** The field for the part of a name and the button that starts the search. */
function SearchForm(props: { project: number }) {
  const blocked = () => (constantsQuery().trim() === "" ? I18N_KEYS.LOOKUP_NEED_QUERY : null);
  const busy = () => runningTab() !== null;
  return (
    <form
      class={styles.row}
      onSubmit={(event) => {
        event.preventDefault();
        if (blocked() === null && !busy()) void findConstants(props.project);
      }}
    >
      <TextInput
        class={styles.field}
        type="search"
        aria-label={t(I18N_KEYS.LOOKUP_CONSTANTS_QUERY_LABEL)}
        placeholder={t(I18N_KEYS.LOOKUP_CONSTANTS_PLACEHOLDER)}
        value={constantsQuery()}
        onInput={(event) => setConstantsQuery(event.currentTarget.value)}
      />
      <PrimaryButton
        type="submit"
        disabled={busy() || blocked() !== null}
        title={blocked() === null ? undefined : t(blocked() ?? I18N_KEYS.LOOKUP_NEED_QUERY)}
      >
        {t(
          runningTab() === LOOKUP_TAB.constants ? I18N_KEYS.LOOKUP_FINDING : I18N_KEYS.LOOKUP_FIND,
        )}
      </PrimaryButton>
    </form>
  );
}

/** The tab "Constants and keys": a part of a name, and what the project has by that name. */
export function ConstantsTab(props: { project: number }) {
  return (
    <>
      <SearchForm project={props.project} />
      <Result outcome={outcomeFor(constantsOutcome(), props.project)}>
        {(answer) => <Found project={props.project} answer={answer} />}
      </Result>
    </>
  );
}
