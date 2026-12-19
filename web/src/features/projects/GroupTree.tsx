import { createMemo, createSignal, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { Button } from "../../shared/ui/Button";
import { DisclosureButton } from "../../shared/ui/DisclosureButton";
import { Pill } from "../../shared/ui/Pill";
import { TextInput } from "../../shared/ui/TextInput";
import { cx } from "../../shared/ui/cx";
import { GROUP_DEPTH_VAR, GROUP_LANGUAGE_CHIPS } from "./consts";
import { BLOCK_REASON, type BlockReason, type BrowseFolder } from "./groupConsts";
import type { Choice } from "./groupChoice";
import { initialOpen, suggestions, visibleRows, type TreeRow } from "./groupTree";
import styles from "./GroupDialog.module.css";

/** Why a folder is blocked, in words. */
function reasonText(reason: BlockReason): string {
  switch (reason.reason) {
    case BLOCK_REASON.same:
      return t(I18N_KEYS.PROJECTS_GROUP_BLOCK_SAME);
    case BLOCK_REASON.inside:
      return t(I18N_KEYS.PROJECTS_GROUP_BLOCK_INSIDE, { by: reason.by });
    default:
      return t(I18N_KEYS.PROJECTS_GROUP_BLOCK_CONTAINS, { by: reason.by });
  }
}

/** The languages of a folder as small labels, the one with most files first. */
export function Languages(props: { folder: BrowseFolder }) {
  return (
    <span class={styles.languages}>
      <For each={props.folder.languages.slice(0, GROUP_LANGUAGE_CHIPS)}>
        {(language) => <Pill compact>{language.language}</Pill>}
      </For>
    </span>
  );
}

/** The arrow in front of a folder that holds folders; other rows keep the room of the arrow. */
function Arrow(props: { row: TreeRow; open: boolean; onToggle: (path: string) => void }) {
  return (
    <Show when={props.row.hasChildren} fallback={<span class={styles.toggleSpace} />}>
      <DisclosureButton
        open={props.open}
        title={props.row.name}
        classes={{ button: styles.toggle ?? "", open: styles.open ?? "" }}
        onToggle={() => props.onToggle(props.row.folder.path)}
      />
    </Show>
  );
}

/** What a row shows after its name: the reason a folder cannot be chosen, else its languages. */
function Found(props: { row: TreeRow; blocked: BlockReason | null; checked: boolean }) {
  return (
    <Show
      when={props.blocked !== null && !props.checked ? props.blocked : null}
      fallback={<Languages folder={props.row.folder} />}
    >
      {(reason) => <span class={styles.reason}>{reasonText(reason())}</span>}
    </Show>
  );
}

/** One row of the tree: arrow, checkbox, name and what was found. */
function Row(props: {
  row: TreeRow;
  open: boolean;
  choice: Choice;
  onToggleOpen: (path: string) => void;
}) {
  const path = () => props.row.folder.path;
  const checked = () => props.choice.has(path());
  const blocked = () => props.choice.blocked(path());
  return (
    <li
      class={cx(styles.row, checked() && styles.checked, blocked() !== null && styles.blocked)}
      style={{ [GROUP_DEPTH_VAR]: props.row.depth }}
    >
      <Arrow row={props.row} open={props.open} onToggle={props.onToggleOpen} />
      <Show when={path() !== ""} fallback={<span class={styles.box} />}>
        <input
          type="checkbox"
          class={styles.box}
          checked={checked()}
          disabled={blocked() !== null && !checked()}
          aria-label={props.row.name}
          onChange={() => props.choice.toggle(path())}
        />
      </Show>
      <span class={styles.name}>{props.row.name}</span>
      <Found row={props.row} blocked={blocked()} checked={checked()} />
    </li>
  );
}

/** The folders that are open and a way to open and close one. */
function useOpen(folders: () => BrowseFolder[]) {
  const [open, setOpen] = createSignal<ReadonlySet<string>>(initialOpen(folders()));
  const toggle = (path: string) =>
    setOpen((all) => {
      const next = new Set(all);
      if (!next.delete(path)) {
        next.add(path);
      }
      return next;
    });
  return { open, toggle };
}

/** The filter and the button "All suggestions". */
function Tools(props: {
  filter: string;
  onFilter: (text: string) => void;
  onSuggestions: () => void;
}) {
  return (
    <div class={styles.tools}>
      <TextInput
        type="search"
        aria-label={t(I18N_KEYS.PROJECTS_GROUP_FILTER)}
        placeholder={t(I18N_KEYS.PROJECTS_GROUP_FILTER)}
        value={props.filter}
        onInput={(event) => props.onFilter(event.currentTarget.value)}
        spellcheck={false}
      />
      <Button small onClick={props.onSuggestions}>
        {t(I18N_KEYS.PROJECTS_GROUP_SUGGESTIONS)}
      </Button>
    </div>
  );
}

/** The tree on the left: a filter, "All suggestions" and the folders. */
export function Tree(props: {
  folders: BrowseFolder[];
  rootName: string;
  choice: Choice;
  taken: string[];
}) {
  const [filter, setFilter] = createSignal("");
  const folds = useOpen(() => props.folders);
  const rows = createMemo(() => visibleRows(props.folders, folds.open(), filter(), props.rootName));
  return (
    <div class={styles.tree}>
      <Tools
        filter={filter()}
        onFilter={setFilter}
        onSuggestions={() => props.choice.addAll(suggestions(props.folders, props.taken))}
      />
      <ul class={styles.rows}>
        <For each={rows()}>
          {(row) => (
            <Row
              row={row}
              open={folds.open().has(row.folder.path)}
              choice={props.choice}
              onToggleOpen={folds.toggle}
            />
          )}
        </For>
      </ul>
    </div>
  );
}
