import { For } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import {
  languageColor,
  languageColors,
  resetLanguageColor,
  resetLanguageColors,
  setLanguageColor,
} from "../../shared/theme/languageColors";
import { Button } from "../../shared/ui/Button";
import { FoldSummary } from "../../shared/ui/FoldSummary";
import { LanguageChip } from "../../shared/ui/LanguageChip";
import { TextInput } from "../../shared/ui/TextInput";
import { sortedOptions } from "../../shared/ui/sortedOptions";
import { LANGUAGE_NAMES } from "../projects/consts";
import { languageName } from "../projects/format";
import { LANGUAGE_SHORT } from "../explorer/consts";
import { COLOR_FIELD_TYPE, DEFAULT_COLOR_SWATCH } from "./consts";
import styles from "./LanguageColorsPanel.module.css";

/** One language: its chip as it looks in the views, the colour field and the way back to the theme. */
function LanguageColorRow(props: { id: string }) {
  const chosen = () => languageColor(props.id);
  return (
    <li class={styles.row}>
      <span class={styles.name}>{languageName(props.id)}</span>
      <LanguageChip id={props.id}>{LANGUAGE_SHORT[props.id] ?? props.id}</LanguageChip>
      <TextInput
        class={styles.field}
        type={COLOR_FIELD_TYPE}
        aria-label={t(I18N_KEYS.SETTINGS_LANGUAGE_COLORS_FIELD, { name: languageName(props.id) })}
        value={chosen() ?? DEFAULT_COLOR_SWATCH}
        onInput={(event) => setLanguageColor(props.id, event.currentTarget.value)}
      />
      <Button small disabled={chosen() === undefined} onClick={() => resetLanguageColor(props.id)}>
        {t(I18N_KEYS.SETTINGS_LANGUAGE_COLORS_RESET)}
      </Button>
    </li>
  );
}

/** The colours of the language chips (tree of the explorer, detail of a symbol, language bar of
 * the projects) in a box that is folded by default. The choice is kept in this browser, like the theme. */
export function LanguageColorsPanel() {
  const ids = () => sortedOptions(Object.keys(LANGUAGE_NAMES), languageName);
  return (
    <details class={styles.panel}>
      <FoldSummary class={styles.head}>
        <span class={styles.title}>{t(I18N_KEYS.SETTINGS_LANGUAGE_COLORS_TITLE)}</span>
      </FoldSummary>
      <div class={styles.body}>
        <p class={styles.note}>{t(I18N_KEYS.SETTINGS_LANGUAGE_COLORS_NOTE)}</p>
        <ul class={styles.list}>
          <For each={ids()}>{(id) => <LanguageColorRow id={id} />}</For>
        </ul>
        <div>
          <Button
            disabled={Object.keys(languageColors()).length === 0}
            onClick={resetLanguageColors}
          >
            {t(I18N_KEYS.SETTINGS_LANGUAGE_COLORS_RESET_ALL)}
          </Button>
        </div>
      </div>
    </details>
  );
}
