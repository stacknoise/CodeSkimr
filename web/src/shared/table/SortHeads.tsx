import { For, Show, type JSX } from "solid-js";
import { t, type MessageKey } from "../i18n/i18n";
import type { TableColumns } from "./columns";
import type { SortState } from "./sort";
import { ActionHead } from "./ActionHead";
import { SortHead } from "./SortHead";

/** The head row of a list of a screen: every head sorts the list when it is pressed and has the
 * handle for its width. */
export function SortHeads(props: {
  columns: TableColumns;
  heads: readonly { id: string; label: MessageKey; number?: boolean }[];
  sort: SortState | null;
  onSort: (next: SortState | null) => void;
  /** The class of a head cell whose column holds numbers. */
  numberClass?: string | undefined;
  /** Head cells after the "Actions" head, if a screen needs more. */
  trailing?: JSX.Element;
}) {
  return (
    <tr>
      <For each={props.heads}>
        {(head) => (
          <SortHead
            columns={props.columns}
            id={head.id}
            label={t(head.label)}
            sort={props.sort}
            numeric={head.number === true}
            numberClass={props.numberClass}
            onSort={props.onSort}
          />
        )}
      </For>
      <Show when={props.columns.actionColumn}>
        <ActionHead />
      </Show>
      {props.trailing}
    </tr>
  );
}
