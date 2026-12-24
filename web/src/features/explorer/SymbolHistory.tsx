import { For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { PROJECTS_ROUTE, TICKETS_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { BareButton } from "../../shared/ui/Button";
import { Facts } from "../../shared/ui/Facts";
import { Pill } from "../../shared/ui/Pill";
import { PROJECT_TAB } from "../projects/consts";
import { ago, count } from "../projects/format";
import { selectProject } from "../projects/page";
import { GIT_AUTHOR_SEPARATOR, GIT_HASH_SHOWN } from "./consts";
import { createSymbolHistory, type SymbolCommit, type SymbolPlace } from "./symbolCommits";
import styles from "./SymbolHistory.module.css";

/** One of the newest commits: hash, subject (text of a foreign repository, shown as text only),
 * author as far as the project shows one, and how long ago. */
function CommitRow(props: { commit: SymbolCommit }) {
  const who = () =>
    props.commit.author === null ? "" : `${props.commit.author}${GIT_AUTHOR_SEPARATOR}`;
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

/** The hint that the history is off, with the way to the tab of the project settings where it is
 * switched on. */
function Off(props: { project: number }) {
  const open = () => {
    selectProject(props.project, PROJECT_TAB.git);
    navigate(PROJECTS_ROUTE.path);
  };
  return (
    <p class={styles.off}>
      {t(I18N_KEYS.EXPLORER_GIT_OFF)}{" "}
      <BareButton class={styles.link} onClick={open}>
        {t(I18N_KEYS.EXPLORER_GIT_OFF_OPEN)}
      </BareButton>
    </p>
  );
}

/** What the Git history says about the selected symbol (mock 122): the source as a chip, when and
 * how often the lines of the symbol changed, and the newest commits. The match is made over the
 * lines of the commits, which the note says. While the project does not read its Git history the
 * panel says so, and while the answer is on its way (or failed) it shows nothing. */
export function SymbolHistory(props: { place: SymbolPlace }) {
  const history = createSymbolHistory(() => props.place);
  return (
    <Show when={history()}>
      {(found) => (
        <Show when={found().enabled} fallback={<Off project={props.place.project} />}>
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
                  <BareButton class={styles.tickets} onClick={() => navigate(TICKETS_ROUTE.path)}>
                    {t(I18N_KEYS.TICKETS_OPEN_TICKETS)}
                  </BareButton>
                </>
              )}
            </Show>
          </section>
        </Show>
      )}
    </Show>
  );
}
