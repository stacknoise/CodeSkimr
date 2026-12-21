import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { inheritedAnswer } from "./inherited";
import { MarkdownView } from "./MarkdownView";
import styles from "./Instructions.module.css";

/** The note on a main project: its approved texts reach all of its sub projects. */
export function MainNote() {
  return (
    <Show when={inheritedAnswer()?.main}>
      <p class={styles.note} role="note">
        {t(I18N_KEYS.INSTR_INHERIT_MAIN)}
      </p>
    </Show>
  );
}

/** What a sub project inherits from its main project: read-only, the texts are changed in the
 * main project (ADR 0269). */
export function Inherited() {
  return (
    <Show when={inheritedAnswer()?.inherited}>
      {(from) => (
        <section class={styles.inherited} aria-label={t(I18N_KEYS.INSTR_INHERIT_TITLE)}>
          <h2>{t(I18N_KEYS.INSTR_INHERIT_HEAD, { main: from().name })}</h2>
          <p class={styles.note}>{t(I18N_KEYS.INSTR_INHERIT_HINT, { main: from().name })}</p>
          <Show
            when={from().texts.length > 0}
            fallback={<p class={styles.note}>{t(I18N_KEYS.INSTR_INHERIT_NONE)}</p>}
          >
            <For each={from().texts}>
              {(text) => (
                <details class={styles.inheritedText}>
                  <summary>
                    {text.title}
                    <Show when={text.approved_by}>
                      {(who) => (
                        <span class={styles.note}>
                          {" "}
                          {t(I18N_KEYS.INSTR_INHERIT_BY, { name: who() })}
                        </span>
                      )}
                    </Show>
                  </summary>
                  <MarkdownView text={text.text} />
                </details>
              )}
            </For>
          </Show>
        </section>
      )}
    </Show>
  );
}
