import { For, Show, createMemo, createSignal, onMount } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { TONE } from "../../shared/ui/consts";
import { NoticeBox } from "../../shared/ui/NoticeBox";
import { Pill } from "../../shared/ui/Pill";
import { SearchField } from "../../shared/ui/SearchField";
import { THIRD_PARTY_SEARCH_ID } from "./consts";
import {
  filterGroups,
  headline,
  loadThirdParty,
  packageCount,
  saveNotices,
  type ThirdPartyFile,
  type ThirdPartyGroup,
} from "./thirdParty";
import styles from "./ThirdPartyPanel.module.css";

/** One licence text with the libraries it covers; the text is folded until the user asks for it. */
function GroupCard(props: { group: ThirdPartyGroup }) {
  const [open, setOpen] = createSignal(false);
  return (
    <section class={styles.group}>
      <div class={styles.head}>
        <Pill tone={TONE.neutral}>{props.group.license}</Pill>
        <b class={styles.title}>{headline(props.group.text)}</b>
        <span class={styles.count}>
          {t(I18N_KEYS.SETTINGS_THIRD_PARTY_LIBRARIES, { count: props.group.packages.length })}
        </span>
        <Button aria-expanded={open()} onClick={() => setOpen(!open())}>
          {open() ? t(I18N_KEYS.SETTINGS_THIRD_PARTY_HIDE) : t(I18N_KEYS.SETTINGS_THIRD_PARTY_SHOW)}
        </Button>
      </div>
      <p class={styles.names}>
        <For each={props.group.packages}>
          {(pkg) => (
            <span class={styles.name}>
              {pkg.name} {pkg.version}
            </span>
          )}
        </For>
      </p>
      <Show when={open()}>
        <Show when={props.group.composed}>
          <p class={styles.composed}>{t(I18N_KEYS.SETTINGS_THIRD_PARTY_COMPOSED)}</p>
        </Show>
        {/* code-plain: a licence text is prose, not source code */}
        <pre class={styles.text}>{props.group.text.trim()}</pre>
      </Show>
    </section>
  );
}

/** Title, counts and the save button of the tab. */
function PanelHeader(props: { file: ThirdPartyFile | null }) {
  return (
    <div class={styles.top}>
      <h2>{t(I18N_KEYS.SETTINGS_THIRD_PARTY_TITLE)}</h2>
      <Show when={props.file}>
        {(loaded) => (
          <span class={styles.summary}>
            {t(I18N_KEYS.SETTINGS_THIRD_PARTY_COUNT, {
              packages: packageCount(loaded().groups),
              texts: loaded().groups.length,
            })}
          </span>
        )}
      </Show>
      <Button disabled={props.file === null} onClick={() => saveNotices(props.file?.groups ?? [])}>
        {t(I18N_KEYS.SETTINGS_THIRD_PARTY_SAVE)}
      </Button>
    </div>
  );
}

/** The tab "Third-party" (ADR 0264, mock 130 B): every licence text once, with the libraries it covers. */
export function ThirdPartyPanel() {
  const [file, setFile] = createSignal<ThirdPartyFile | null>(null);
  const [failed, setFailed] = createSignal(false);
  const [query, setQuery] = createSignal("");
  onMount(() => {
    void loadThirdParty().then((loaded) => (loaded === null ? setFailed(true) : setFile(loaded)));
  });
  const shown = createMemo(() => filterGroups(file()?.groups ?? [], query()));
  return (
    <div class={styles.panel}>
      <PanelHeader file={file()} />
      <p class={styles.note}>{t(I18N_KEYS.SETTINGS_THIRD_PARTY_NOTE)}</p>
      <SearchField
        id={THIRD_PARTY_SEARCH_ID}
        label={t(I18N_KEYS.SETTINGS_THIRD_PARTY_SEARCH)}
        value={query()}
        onInput={setQuery}
      />
      <Show when={failed()}>
        <NoticeBox text={t(I18N_KEYS.SETTINGS_THIRD_PARTY_FAILED)} alert />
      </Show>
      <Show when={file() !== null && shown().length === 0}>
        <p class={styles.note}>{t(I18N_KEYS.TABLE_EMPTY)}</p>
      </Show>
      <For each={shown()}>{(group) => <GroupCard group={group} />}</For>
    </div>
  );
}
