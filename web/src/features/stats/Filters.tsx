import { For, Show, createMemo } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import type { MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { languageName } from "../projects/format";
import { KINDS, LANGUAGE_ALL, ORDERS, TAB, UNUSED_FILTERS } from "./consts";
import {
  setStatsAssessment,
  setStatsHideLeftOut,
  setStatsKinds,
  setStatsLanguage,
  setStatsOrder,
  statsAssessment,
  statsHideLeftOut,
  statsKinds,
  statsLanguage,
  statsOrder,
} from "./stats";
import type { RankingName } from "./types";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { Select } from "../../shared/ui/Select";
import { ToggleGroup } from "../../shared/ui/ToggleGroup";
import styles from "./Filters.module.css";

/** A row of buttons of which one is pressed. */
function Choice<Id extends string | null>(props: {
  label: MessageKey;
  options: readonly { id: Id; label: MessageKey }[];
  current: Id;
  onChoose: (id: Id) => void;
}) {
  return (
    <div class={styles.field}>
      <span class={styles.label}>{t(props.label)}</span>
      <ToggleGroup
        label={t(props.label)}
        options={props.options.map((option) => ({ id: option.id, text: t(option.label) }))}
        value={props.current}
        onChange={props.onChoose}
      />
    </div>
  );
}

/** The text with a capital first letter, in the language of the screen. */
function capital(text: string): string {
  return text.charAt(0).toLocaleUpperCase(currentLanguage()) + text.slice(1);
}

/** The choices of the filter: "all" first, then the others sorted by their text in the language
 * of the screen. */
function unusedChoices(): { id: string; text: string }[] {
  const choose = (id: string, label: MessageKey) => ({ id, text: capital(t(label)) });
  const sorted = sortedOptions(
    UNUSED_FILTERS.map((entry) => choose(entry.id, entry.label)),
    (entry) => entry.text,
  );
  return [choose(LANGUAGE_ALL, I18N_KEYS.STATS_ASSESSMENT_ALL), ...sorted];
}

/** The assessment or reason the unused symbols are cut to, as a list (it holds more choices than
 * a row of buttons shows). */
function UnusedFilterField() {
  const choices = createMemo(unusedChoices);
  return (
    <label class={styles.field}>
      <span class={styles.label}>{t(I18N_KEYS.STATS_FILTER_ASSESSMENT)}</span>
      <Select
        value={statsAssessment() ?? LANGUAGE_ALL}
        onChange={(event) =>
          setStatsAssessment(
            UNUSED_FILTERS.find((entry) => entry.id === event.currentTarget.value)?.id ?? null,
          )
        }
      >
        <For each={choices()}>
          {(entry) => (
            <option value={entry.id} selected={entry.id === (statsAssessment() ?? LANGUAGE_ALL)}>
              {entry.text}
            </option>
          )}
        </For>
      </Select>
    </label>
  );
}

/** The switch that hides the symbols which the exception list leaves out; it is on by default. */
function HideLeftOutField() {
  return (
    <label class={styles.field}>
      <input
        type="checkbox"
        checked={statsHideLeftOut()}
        onChange={(event) => setStatsHideLeftOut(event.currentTarget.checked)}
      />
      {t(I18N_KEYS.STATS_HIDE_LEFT_OUT)}
    </label>
  );
}

function LanguageField(props: { languages: string[] }) {
  return (
    <label class={styles.field}>
      <span class={styles.label}>{t(I18N_KEYS.STATS_FILTER_LANGUAGE)}</span>
      <Select
        value={statsLanguage() ?? LANGUAGE_ALL}
        onChange={(event) => setStatsLanguage(event.currentTarget.value || null)}
      >
        <option value={LANGUAGE_ALL}>{t(I18N_KEYS.STATS_LANGUAGE_ALL)}</option>
        <For each={sortedOptions(props.languages, languageName)}>
          {(language) => (
            <option value={language} selected={language === statsLanguage()}>
              {languageName(language)}
            </option>
          )}
        </For>
      </Select>
    </label>
  );
}

/** The filters of a ranking: kind and language always, the sort order for the most used symbols
 * and the assessment for the ones without usages. */
export function Filters(props: { ranking: RankingName; languages: string[] }) {
  return (
    <div class={styles.bar}>
      <Show when={props.ranking !== TAB.complexity}>
        <Choice
          label={I18N_KEYS.STATS_FILTER_KINDS}
          options={KINDS}
          current={statsKinds()}
          onChoose={setStatsKinds}
        />
      </Show>
      <LanguageField languages={props.languages} />
      <Show when={props.ranking === TAB.mostUsed}>
        <Choice
          label={I18N_KEYS.STATS_FILTER_ORDER}
          options={ORDERS}
          current={statsOrder()}
          onChoose={setStatsOrder}
        />
        <span class={styles.legend}>
          <i class={styles.certain} /> {t(I18N_KEYS.STATS_LEGEND_CERTAIN)}
          <i class={styles.probable} /> {t(I18N_KEYS.STATS_LEGEND_PROBABLE)}
        </span>
      </Show>
      <Show when={props.ranking === TAB.unused}>
        <UnusedFilterField />
        <HideLeftOutField />
      </Show>
    </div>
  );
}
