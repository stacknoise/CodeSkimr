import { For, Show } from "solid-js";
import { moveAlongTabs } from "../keys/tabs";
import { cx } from "./cx";
import styles from "./TabBar.module.css";

/** `tabindex` of the selected tab and of the others (the arrow keys reach them). */
const TAB_STOP = { on: 0, off: -1 } as const;

/** One tab of the bar: its id, its text and, if it has one, the number of what it holds. */
export interface TabItem<Id extends string> {
  id: Id;
  label: string;
  count?: number;
  /** Why the tab cannot be shown now; the tab is greyed out and says it as its tooltip. */
  off?: string | undefined;
}

/** One tab button. */
function Tab<Id extends string>(props: {
  tab: TabItem<Id>;
  on: boolean;
  id: string;
  onSelect: (id: Id) => void;
}) {
  return (
    <button
      type="button"
      role="tab"
      id={props.id}
      aria-selected={props.on}
      tabindex={props.on ? TAB_STOP.on : TAB_STOP.off}
      class={cx(styles.tab, props.on && styles.on, props.tab.off !== undefined && styles.off)}
      aria-disabled={props.tab.off !== undefined ? true : undefined}
      title={props.tab.off}
      onClick={() => props.tab.off === undefined && props.onSelect(props.tab.id)}
    >
      {props.tab.label}
      <Show when={props.tab.count !== undefined}>
        <span class={styles.count}>{props.tab.count}</span>
      </Show>
    </button>
  );
}

/** A row of tabs in the look of the screens "Bridges" and "Conventions": the tab that is shown is
 * marked, an arrow key moves to the next or previous tab and only the selected one is reached
 * with the `Tab` key. A tab button has the id `idPrefix + tab id`. */
export function TabBar<Id extends string>(props: {
  tabs: readonly TabItem<Id>[];
  current: Id;
  idPrefix: string;
  label?: string;
  onSelect: (id: Id) => void;
}) {
  const ids = () => props.tabs.map((tab) => tab.id);
  return (
    <div
      class={styles.tabs}
      role="tablist"
      aria-label={props.label}
      onKeyDown={(event) =>
        moveAlongTabs(event, ids(), props.current, props.onSelect, props.idPrefix)
      }
    >
      <For each={props.tabs}>
        {(tab) => (
          <Tab
            tab={tab}
            on={props.current === tab.id}
            id={`${props.idPrefix}${tab.id}`}
            onSelect={props.onSelect}
          />
        )}
      </For>
    </div>
  );
}
