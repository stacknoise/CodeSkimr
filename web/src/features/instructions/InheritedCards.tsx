import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { TEXT_SPACE, TONE } from "../../shared/ui/consts";
import { Pill } from "../../shared/ui/Pill";
import { inheritedAnswer, inheritedTexts } from "./inheritedStore";
import { MarkdownView } from "./MarkdownView";
import styles from "./PlacePanel.module.css";

/** The texts of the main project that apply here too (mock 162): read-only cards with the chip
 * that names the main project. They are changed in the main project, so there is no button. */
export function InheritedCards() {
  const main = () => inheritedAnswer()?.inherited?.name ?? "";
  return (
    <Show when={inheritedTexts().length > 0}>
      <ul class={styles.cards} aria-label={t(I18N_KEYS.INSTR_INHERIT_TITLE)}>
        <For each={inheritedTexts()}>
          {(text) => (
            <li class={`${styles.card} ${styles.inherited}`}>
              <h3 class={styles.title}>{text.title}</h3>
              <p class={styles.meta}>
                <Pill tone={TONE.neutral}>
                  {t(I18N_KEYS.INSTR_PLACE_INHERITED, { main: main() })}
                </Pill>
                {TEXT_SPACE}
                {t(I18N_KEYS.INSTR_PLACE_INHERITED_LOCK)}
              </p>
              <div class={styles.text}>
                <MarkdownView text={text.text} />
              </div>
            </li>
          )}
        </For>
      </ul>
    </Show>
  );
}
