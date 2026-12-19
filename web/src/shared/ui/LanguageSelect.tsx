import { For } from "solid-js";
import { t } from "../i18n/i18n";
import { I18N_KEYS } from "../i18n/keys";
import { languageName } from "../../features/projects/format";
import { Select } from "./Select";
import { sortedOptions } from "./sortedOptions";
import { LANGUAGE_FILTER_ALL } from "./consts";
import { cx } from "./cx";
import styles from "./LanguageSelect.module.css";

/** The dropdown that cuts a view to the code of one language: "all languages" first, then the
 * languages of the project by their names. `null` stands for all languages. */
export function LanguageSelect(props: {
  languages: readonly string[];
  value: string | null;
  onChange: (language: string | null) => void;
  /** The class of the label where the bar around it sets its labels in another style. */
  labelClass?: string | undefined;
}) {
  return (
    <label class={styles.field}>
      <span class={cx(props.labelClass)}>{t(I18N_KEYS.LANGUAGE_FILTER_LABEL)}</span>
      <Select
        value={props.value ?? LANGUAGE_FILTER_ALL}
        onChange={(event) =>
          props.onChange(
            event.currentTarget.value === LANGUAGE_FILTER_ALL ? null : event.currentTarget.value,
          )
        }
      >
        <option value={LANGUAGE_FILTER_ALL}>{t(I18N_KEYS.LANGUAGE_FILTER_ALL)}</option>
        <For each={sortedOptions([...props.languages], languageName)}>
          {(language) => <option value={language}>{languageName(language)}</option>}
        </For>
      </Select>
    </label>
  );
}
