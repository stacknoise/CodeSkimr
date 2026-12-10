import { createEffect, createSignal, For, on, onCleanup, Show } from "solid-js";
import { t } from "../i18n/i18n";
import { I18N_KEYS } from "../i18n/keys";
import { languageName } from "../../features/projects/format";
import { certainPercent, type Judged, type JudgedScan, readJudged, totalOf } from "./judged";
import { ShareBar } from "./ShareBar";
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

/** One bar per language of the scan, so that a language whose references are all presumed
 * (TypeScript without an indexer) does not hide behind the good numbers of the others. */
function Languages(props: { languages: JudgedScan["languages"] }) {
  return (
    <Show when={props.languages.some((share) => totalOf(share) > 0)}>
      <ul class={styles.languages}>
        <For each={props.languages.filter((share) => totalOf(share) > 0)}>
          {(share) => (
            <li class={styles.language}>
              <span class={styles.languageName}>{languageName(share.language)}</span>
              <ShareBar
                shares={share}
                label={t(I18N_KEYS.CERTAINTY_JUDGED_BAR, { percent: certainPercent(share) })}
              />
              <span class={styles.languageShare}>
                {t(I18N_KEYS.CERTAINTY_JUDGED_LANGUAGE, { percent: certainPercent(share) })}
              </span>
            </li>
          )}
        </For>
      </ul>
    </Show>
  );
}

/** The bar, its legend and the bars per language, for a scan that has references. */
function Shares(props: { judged: JudgedScan }) {
  return (
    <>
      <ShareBar
        shares={props.judged}
        label={t(I18N_KEYS.CERTAINTY_JUDGED_BAR, { percent: certainPercent(props.judged) })}
      />
      <p class={styles.legend}>
        <span class={styles.keyCertain}>{t(I18N_KEYS.CERTAINTY_JUDGED_LEGEND_CERTAIN)}</span>
        <span class={styles.keyPresumed}>{t(I18N_KEYS.CERTAINTY_JUDGED_LEGEND_PRESUMED)}</span>
      </p>
      <Languages languages={props.judged.languages} />
    </>
  );
}

/** The card itself: title, sentence and, if there are references, the bars. */
function Card(props: { judged: JudgedScan }) {
  return (
    <section class={styles.card} aria-label={t(I18N_KEYS.CERTAINTY_JUDGED_TITLE)}>
      <h2 class={styles.title}>{t(I18N_KEYS.CERTAINTY_JUDGED_TITLE)}</h2>
      <Sentence judged={props.judged} />
      <Show when={totalOf(props.judged) > 0}>
        <Shares judged={props.judged} />
      </Show>
    </section>
  );
}

/** The card "How sure is this result?" (ADR 0181, Mock 73 A): the screens whose rules judge only
 * the certain references say how many of them there are. Absent without a scan. */
export function JudgedOn(props: { project: number | null }) {
  const [judged, setJudged] = createSignal<JudgedScan | null>(null);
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
  return <Show when={judged()}>{(value) => <Card judged={value()} />}</Show>;
}
