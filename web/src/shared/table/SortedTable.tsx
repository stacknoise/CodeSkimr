import type { JSX } from "solid-js";
import type { MessageKey } from "../i18n/i18n";
import type { TableColumns } from "./columns";
import { ColumnWidths } from "./ResizableHead";
import type { SortState } from "./sort";
import { SortHeads } from "./SortHeads";

/** A table with sortable heads, handles for the widths of its columns and the rows the caller
 * hands in as children. */
export function SortedTable(props: {
  class?: string | undefined;
  columns: TableColumns;
  heads: readonly { id: string; label: MessageKey }[];
  sort: SortState | null;
  onSort: (next: SortState | null) => void;
  children: JSX.Element;
}) {
  return (
    <table class={props.class} {...props.columns.attrs()}>
      <ColumnWidths columns={props.columns} />
      <thead>
        <SortHeads
          columns={props.columns}
          heads={props.heads}
          sort={props.sort}
          onSort={props.onSort}
        />
      </thead>
      <tbody>{props.children}</tbody>
    </table>
  );
}
