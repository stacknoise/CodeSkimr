import { createMemo, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { TONE } from "../../shared/ui/consts";
import { Pill } from "../../shared/ui/Pill";
import { TextInput } from "../../shared/ui/TextInput";
import type { BrowseFolder, SubChoice } from "./groupConsts";
import type { Choice } from "./groupChoice";
import { Languages } from "./GroupTree";
import styles from "./GroupDialog.module.css";

/** The card of one project that will be created, with a name the user can change. */
function SubCard(props: {
  sub: () => SubChoice;
  number: number;
  folder: BrowseFolder | undefined;
  onRename: (name: string) => void;
}) {
  return (
    <div class={styles.card}>
      <div class={styles.cardHead}>
        <span>{t(I18N_KEYS.PROJECTS_GROUP_PROJECT_NUMBER, { number: props.number })}</span>
        <Pill tone={TONE.accent} compact>
          {t(I18N_KEYS.PROJECTS_GROUP_NEW)}
        </Pill>
      </div>
      <TextInput
        value={props.sub().name}
        aria-label={t(I18N_KEYS.PROJECTS_GROUP_NAME_OF, { number: props.number })}
        onInput={(event) => props.onRename(event.currentTarget.value)}
        spellcheck={false}
      />
      <code class={styles.path}>{props.sub().path}</code>
      <Show when={props.folder}>{(found) => <Languages folder={found()} />}</Show>
    </div>
  );
}

/** The card of the main project, which holds the sub projects together and scans nothing. */
function MainCard(props: { name: string }) {
  return (
    <div class={styles.card}>
      <div class={styles.cardHead}>
        <span>{t(I18N_KEYS.PROJECTS_GROUP_MAIN, { name: props.name })}</span>
        <Pill compact>{t(I18N_KEYS.PROJECTS_GROUP_MAIN_CHIP)}</Pill>
      </div>
      <p class={styles.hint}>{t(I18N_KEYS.PROJECTS_GROUP_MAIN_TEXT)}</p>
    </div>
  );
}

/** The preview on the right: the projects that will be created, with names the user can change,
 * and what happens to the main project. */
export function Preview(props: {
  choice: Choice;
  folders: BrowseFolder[];
  mainName: string;
  existing: boolean;
}) {
  // Keyed by path (a string), so renaming one project keeps its input and thus the focus.
  const paths = createMemo(() => props.choice.chosen().map((sub) => sub.path));
  const subOf = (path: string) => () =>
    props.choice.chosen().find((sub) => sub.path === path) ?? { path, name: "" };
  return (
    <div class={styles.preview}>
      <h3 class={styles.heading}>{t(I18N_KEYS.PROJECTS_GROUP_WILL_CREATE)}</h3>
      <Show
        when={props.choice.chosen().length > 0}
        fallback={<p class={styles.hint}>{t(I18N_KEYS.PROJECTS_GROUP_NONE_CHOSEN)}</p>}
      >
        <For each={paths()}>
          {(path, index) => (
            <SubCard
              sub={subOf(path)}
              number={index() + 1}
              folder={props.folders.find((folder) => folder.path === path)}
              onRename={(name) => props.choice.rename(path, name)}
            />
          )}
        </For>
      </Show>
      <Show when={!props.existing}>
        <MainCard name={props.mainName} />
      </Show>
    </div>
  );
}
