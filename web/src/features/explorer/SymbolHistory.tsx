import { For, Show } from "solid-js";
import { currentLanguage, t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { PROJECTS_ROUTE, TICKETS_ROUTE } from "../../app/consts";
import { navigate } from "../../app/router";
import { BareButton } from "../../shared/ui/Button";
import { Facts } from "../../shared/ui/Facts";
import { Pill } from "../../shared/ui/Pill";
import { MS_PER_SECOND, PROJECT_TAB } from "../projects/consts";
import { ago, count } from "../projects/format";
import { selectProject } from "../projects/page";
import { GIT_AUTHOR_SEPARATOR, GIT_BLAME_READY, GIT_HASH_SHOWN, GIT_MONTH_SHOWN } from "./consts";
import { showAllCommits } from "./allCommits";
import { createSymbolBlame, type SymbolBlame } from "./symbolBlame";
import { createSymbolHistory, type SymbolCommit, type SymbolPlace } from "./symbolCommits";
import styles from "./SymbolHistory.module.css";

/** One of the newest commits: hash, subject (text of a foreign repository, shown as text only),
 * author as far as the project shows one, and how long ago. */
export function CommitRow(props: { commit: SymbolCommit }) {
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

/** The words for the main author: the name and the share, or why there is none. */
function authorText(blame: SymbolBlame): string {
  if (blame.state === GIT_BLAME_READY) {
    const main = blame.main;
    if (main !== null && main.author !== null) {
      return t(I18N_KEYS.EXPLORER_GIT_AUTHOR_SHARE, { name: main.author, share: main.share });
    }
    return t(
      main !== null && main.share > 0
        ? I18N_KEYS.EXPLORER_GIT_AUTHOR_HIDDEN
        : I18N_KEYS.EXPLORER_GIT_AUTHOR_NONE,
    );
  }
  const reasons = {
    too_big: I18N_KEYS.EXPLORER_GIT_AUTHOR_TOO_BIG,
    too_slow: I18N_KEYS.EXPLORER_GIT_AUTHOR_TOO_SLOW,
    busy: I18N_KEYS.EXPLORER_GIT_AUTHOR_BUSY,
    unavailable: I18N_KEYS.EXPLORER_GIT_AUTHOR_UNAVAILABLE,
    off: I18N_KEYS.EXPLORER_GIT_AUTHOR_UNAVAILABLE,
  } as const;
  return t(reasons[blame.state]);
}

/** How long the symbol has been in the project: from the oldest commit that changed its lines (the
 * month, and "or earlier" while older commits were not read). */
function ageText(oldest: SymbolCommit, more: boolean): string {
  const month = new Date(oldest.committed * MS_PER_SECOND).toISOString().slice(0, GIT_MONTH_SHOWN);
  return t(more ? I18N_KEYS.EXPLORER_GIT_AGE_SINCE_MORE : I18N_KEYS.EXPLORER_GIT_AGE_SINCE, {
    month,
  });
}

/** The summary facts: when it changed last, how often, how long it has been there and, once it is
 * known, who wrote most of it and at which commit the blame stands. */
function Summary(props: {
  latest: SymbolCommit;
  oldest: SymbolCommit;
  total: number;
  more: boolean;
  blame: SymbolBlame | null | undefined;
}) {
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
    ...(props.blame
      ? [{ label: t(I18N_KEYS.EXPLORER_GIT_AUTHOR), value: authorText(props.blame) }]
      : []),
    { label: t(I18N_KEYS.EXPLORER_GIT_AGE), value: ageText(props.oldest, props.more) },
    ...(props.blame?.stand
      ? [
          {
            label: t(I18N_KEYS.EXPLORER_GIT_STAND),
            value: props.blame.stand.slice(0, GIT_HASH_SHOWN),
          },
        ]
      : []),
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
      {t(I18N_KEYS.EXPLORER_GIT_OFF)}
      <BareButton class={styles.link} onClick={open}>
        {t(I18N_KEYS.EXPLORER_GIT_OFF_OPEN)}
      </BareButton>
    </p>
  );
}

/** The ways on from the panel: all commits of the symbol, and the tickets. */
function Buttons(props: { place: SymbolPlace; name: string }) {
  return (
    <div class={styles.buttons}>
      <BareButton
        class={styles.tickets}
        onClick={() => showAllCommits({ place: props.place, name: props.name })}
      >
        {t(I18N_KEYS.EXPLORER_GIT_ALL_COMMITS)}
      </BareButton>
      <BareButton class={styles.tickets} onClick={() => navigate(TICKETS_ROUTE.path)}>
        {t(I18N_KEYS.TICKETS_OPEN_TICKETS)}
      </BareButton>
    </div>
  );
}

/** What the Git history says about the selected symbol (mock 122): the source as a chip, when and
 * how often the lines of the symbol changed, and the newest commits. The match is made over the
 * lines of the commits, which the note says. While the project does not read its Git history the
 * panel says so, and while the answer is on its way (or failed) it shows nothing. */
export function SymbolHistory(props: { place: SymbolPlace; name: string }) {
  const history = createSymbolHistory(() => props.place);
  const blame = createSymbolBlame(() => props.place);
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
                  <Summary
                    latest={latest()}
                    oldest={found().commits[found().commits.length - 1] ?? latest()}
                    total={found().total}
                    more={found().more}
                    blame={blame()}
                  />
                  <ul class={styles.list}>
                    <For each={found().latest}>{(commit) => <CommitRow commit={commit} />}</For>
                  </ul>
                  <p class={styles.note}>{t(I18N_KEYS.EXPLORER_GIT_APPROXIMATE)}</p>
                  <Buttons place={props.place} name={props.name} />
                </>
              )}
            </Show>
          </section>
        </Show>
      )}
    </Show>
  );
}
