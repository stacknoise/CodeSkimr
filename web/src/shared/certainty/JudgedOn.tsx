import { createEffect, createSignal, on, onCleanup, Show } from "solid-js";
import { t } from "../i18n/i18n";
import { I18N_KEYS } from "../i18n/keys";
import { certainPercent, type Judged, readJudged, totalOf } from "./judged";
import styles from "./JudgedOn.module.css";

/** The sentence under the title: how many references are certain and that only those are judged. */
function Sentence(props: { judged: Judged }) {
  const text = () =>
    props.judged.presumed === 0
      ? t(I18N_KEYS.CERTAINTY_JUDGED_ALL, { total: totalOf(props.judged) })
      : t(I18N_KEYS.CERTAINTY_JUDGED_SENTENCE, {
          certain: props.judged.certain,
          total: totalOf(props.judged),
          percent: certainPercent(props.judged),
          presumed: props.judged.presumed,
        });
  return (
    <p class={styles.sentence}>
      {totalOf(props.judged) === 0 ? t(I18N_KEYS.CERTAINTY_JUDGED_NONE) : text()}
    </p>
  );
}

/** The bar of the two shares: certain filled, presumed hatched. */
function Bar(props: { judged: Judged }) {
  const percent = () => certainPercent(props.judged);
  return (
    <div
      class={styles.bar}
      role="img"
      aria-label={t(I18N_KEYS.CERTAINTY_JUDGED_BAR, { percent: percent() })}
    >
      <span class={styles.certain} style={{ width: `${percent()}%` }} />
      <span class={styles.presumed} />
    </div>
  );
}

/** The card "How sure is this result?" (ADR 0181, Mock 73 A): the screens whose rules judge only
 * the certain references say how many of them there are. Absent without a scan. */
export function JudgedOn(props: { project: number | null }) {
  const [judged, setJudged] = createSignal<Judged | null>(null);
  createEffect(
    on(
      () => props.project,
      (project) => {
        setJudged(null);
        if (project === null) {
          return;
        }
        // One controller per run: a project that is no longer shown never writes its numbers.
        const abort = new AbortController();
        onCleanup(() => abort.abort());
        void readJudged(project, abort.signal).then((read) => {
          if (!abort.signal.aborted) {
            setJudged(read);
          }
        });
      },
    ),
  );
  return (
    <Show when={judged()}>
      {(value) => (
        <section class={styles.card} aria-label={t(I18N_KEYS.CERTAINTY_JUDGED_TITLE)}>
          <h2 class={styles.title}>{t(I18N_KEYS.CERTAINTY_JUDGED_TITLE)}</h2>
          <Sentence judged={value()} />
          <Show when={totalOf(value()) > 0}>
            <Bar judged={value()} />
            <p class={styles.legend}>
              <span class={styles.keyCertain}>{t(I18N_KEYS.CERTAINTY_JUDGED_LEGEND_CERTAIN)}</span>
              <span class={styles.keyPresumed}>
                {t(I18N_KEYS.CERTAINTY_JUDGED_LEGEND_PRESUMED)}
              </span>
            </p>
          </Show>
        </section>
      )}
    </Show>
  );
}
