import { cx } from "./cx";

/** Whether a tab can be reached with the `Tab` key: only the selected one (the pattern of a tab
 * list; the arrows move between the others). */
const TAB_STOP_REACHABLE = 0;
const TAB_STOP_SKIPPED = -1;

/** One tab of a drawer, with the number of what it holds. The classes come from the drawer, so the
 * tabs of all drawers look alike and each keeps its own style file. */
export function CountTab(props: {
  id: string;
  panel: string;
  name: string;
  count: number;
  on: boolean;
  classes: Readonly<Record<string, string | undefined>>;
  onSelect: () => void;
}) {
  return (
    <button
      type="button"
      role="tab"
      id={props.id}
      class={cx(props.classes["tab"], props.on && props.classes["on"])}
      aria-selected={props.on}
      aria-controls={props.panel}
      tabIndex={props.on ? TAB_STOP_REACHABLE : TAB_STOP_SKIPPED}
      onClick={() => props.onSelect()}
    >
      <span>{props.name}</span>
      <b class={props.classes["count"]}>{props.count}</b>
    </button>
  );
}
