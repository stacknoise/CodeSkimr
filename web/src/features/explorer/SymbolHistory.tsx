import { For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Facts } from "../../shared/ui/Facts";
import { Pill } from "../../shared/ui/Pill";
import { ago, count } from "../projects/format";
import { GIT_HASH_SHOWN } from "./consts";
import { createSymbolHistory, type SymbolCommit, type SymbolPlace } from "./symbolHistory";
import styles from "./SymbolHistory.module.css";

/** One of the newest commits: hash, subject (text of a foreign repository, shown as text only),
 * author as far as the project shows one, and how long ago. */
function CommitRow(props: { commit: SymbolCommit }) {
  const who = () => (props.commit.author === null ? "" : `${props.commit.author} · `);
  return (
    <li class={styles.commit} title={props.commit.subject}>
      <span class={styles.hash}>{props.commit.commit.slice(0, GIT_HASH_SHOWN)}</span>
      <span class={styles.subject}>{props.commit.subject}</span>
      <span class={styles.when}>
        {who()}
        {ago(props.commit.committed, Date.now(), currentLanguage())}
      </span>
    </li>
  );
}

/** The summary facts: when it changed last and how often. */
function Summary(props: { latest: SymbolCommit; total: number; more: boolean }) {
  const items = () => [
    {
      label: t(I18N_KEYS.EXPLORER_GIT_LAST),
      value: ago(props.latest.committed, Date.now(), currentLanguage()),
    },
    {
      label: t(I18N_KEYS.EXPLORER_GIT_CHANGES),
      value: t(
        props.more ? I18N_KEYS.EXPLORER_GIT_CHANGES_MORE : I18N_KEYS.EXPLORER_GIT_CHANGES_COUNT,
        { count: count(props.total, currentLanguage()) },
      ),
    },
  ];
  return <Facts items={items()} />;
}

/** What the Git history says about the selected symbol (mock 122): the source as a chip, when and
 * how often the lines of the symbol changed, and the newest commits. The match is made over the
 * lines of the commits, which the note says. It shows nothing while the project does not read its
 * Git history, and nothing while the answer is on its way. */
export function SymbolHistory(props: { place: SymbolPlace }) {
  const history = createSymbolHistory(() => props.place);
  return (
    <Show when={history()}>
      {(found) => (
        <Show when={found().enabled}>
          <section class={styles.history} aria-label={t(I18N_KEYS.EXPLORER_GIT_TITLE)}>
            <h3 class={styles.head}>
              {t(I18N_KEYS.EXPLORER_GIT_TITLE)}
              <Pill compact>{t(I18N_KEYS.EXPLORER_GIT_SOURCE)}</Pill>
            </h3>
            <Show
              when={found().latest[0]}
              fallback={<p class={styles.note}>{t(I18N_KEYS.EXPLORER_GIT_NONE)}</p>}
            >
              {(latest) => (
                <>
                  <Summary latest={latest()} total={found().total} more={found().more} />
                  <ul class={styles.list}>
                    <For each={found().latest}>{(commit) => <CommitRow commit={commit} />}</For>
                  </ul>
                  <p class={styles.note}>{t(I18N_KEYS.EXPLORER_GIT_APPROXIMATE)}</p>
                </>
              )}
            </Show>
          </section>
        </Show>
      )}
    </Show>
  );
}
