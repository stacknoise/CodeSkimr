import { For } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { BareButton } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import { RADIO_ROLE } from "./consts";
import { LAYOUT, type Layout } from "./groupConsts";
import styles from "./LayoutCards.module.css";

/** The two cards of the choice: the layout, the key of its title and its sentence. */
function layoutCards(mainName: string) {
  return [
    [
      LAYOUT.single,
      I18N_KEYS.PROJECTS_LAYOUT_SINGLE_TITLE,
      t(I18N_KEYS.PROJECTS_LAYOUT_SINGLE_TEXT),
    ],
    [
      LAYOUT.group,
      I18N_KEYS.PROJECTS_LAYOUT_GROUP_TITLE,
      t(I18N_KEYS.PROJECTS_LAYOUT_GROUP_TEXT, { name: mainName }),
    ],
  ] as const;
}

/** The two cards "One project" and "Several sub projects" (mock 106 B): a choice of two ways to add
 * a source, with a sentence each, because what follows weighs a lot for the user. */
export function LayoutCards(props: {
  layout: Layout;
  onLayout: (layout: Layout) => void;
  mainName: string;
}) {
  const cards = () => layoutCards(props.mainName);
  return (
    <div class={styles.field}>
      <span class={styles.label} id="layout-label">
        {t(I18N_KEYS.PROJECTS_LAYOUT_LABEL)}
      </span>
      <div class={styles.cards} role="radiogroup" aria-labelledby="layout-label">
        <For each={cards()}>
          {([layout, title, text]) => (
            <BareButton
              role={RADIO_ROLE}
              aria-checked={props.layout === layout}
              class={cx(styles.card, props.layout === layout && styles.chosen)}
              onClick={() => props.onLayout(layout)}
            >
              <span class={styles.cardTitle}>{t(title)}</span>
              <span class={styles.cardText}>{text}</span>
            </BareButton>
          )}
        </For>
      </div>
    </div>
  );
}
