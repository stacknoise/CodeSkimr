import { type Accessor, type JSX, type Resource, Show } from "solid-js";
import { t, type MessageKey } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import styles from "./Lists.module.css";

/** The texts of a list of the tab "Scan": its title, how it counts its entries, and what it says
 * when the read failed or when there is no entry. */
export interface ListTexts {
  title: MessageKey;
  count: MessageKey;
  failed: MessageKey;
  empty: MessageKey;
  /** One line of what the list holds, next to its count. */
  hint?: MessageKey;
}

/** The head of a list of the tab "Scan" (ADR 0155): the title, the number of entries as a badge and
 * optionally one line of what the list holds. Every list of the tab uses it, so they look alike. */
export function ListHead(props: { title: string; count: string; hint?: string | undefined }) {
  return (
    <div class={styles.title}>
      <h3>{props.title}</h3>
      <span class={styles.keep}>{props.count}</span>
      <Show when={props.hint}>{(hint) => <span class={styles.hint}>{hint()}</span>}</Show>
    </div>
  );
}

/** The frame of a list of the tab "Scan" (ADR 0155): the title with the number of entries, the note
 * when the answer failed or is empty, and else the table that `children` draws from the answer.
 * `children` gets the answer as an accessor and runs once: a new answer must update the table that
 * stands, not build it again (a handle that is being dragged would lose its table). */
export function ListSection<A>(props: {
  answer: Resource<A>;
  texts: ListTexts;
  entries: (answer: A) => number;
  children: (answer: Accessor<A>) => JSX.Element;
}) {
  return (
    <section class={styles.history} aria-label={t(props.texts.title)}>
      <Show when={props.answer.error}>
        <div class={styles.note} role="status">
          {t(props.texts.failed)}
        </div>
      </Show>
      <Show when={props.answer.error ? undefined : props.answer.latest}>
        {(list) => (
          <>
            <ListHead
              title={t(props.texts.title)}
              count={t(props.texts.count, { count: props.entries(list()) })}
              hint={props.texts.hint === undefined ? undefined : t(props.texts.hint)}
            />
            <Show
              when={props.entries(list()) > 0}
              fallback={<div class={styles.note}>{t(props.texts.empty)}</div>}
            >
              {props.children(list)}
            </Show>
          </>
        )}
      </Show>
    </section>
  );
}
