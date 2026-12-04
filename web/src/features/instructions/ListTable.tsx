import type { JSX } from "solid-js";
import type { MessageKey } from "../../shared/i18n/i18n";
import type { TableColumns } from "../../shared/table/columns";
import { ColumnWidths } from "../../shared/table/ResizableHead";
import type { SortState } from "../../shared/table/sort";
import { SortHeads } from "../../shared/table/SortHeads";
import styles from "./Instructions.module.css";

/** A table of this screen: sortable heads with a handle for the width of every column, left
 * aligned, and the rows the caller gives. */
export function ListTable(props: {
  label: string;
  columns: TableColumns;
  heads: readonly { id: string; label: MessageKey; number?: boolean }[];
  sort: SortState | null;
  onSort: (next: SortState | null) => void;
  children: JSX.Element;
  /** Classes of another screen that reuses this table, instead of the ones of this screen. */
  classes?: { wrap: string; table: string };
}) {
  return (
    <div class={props.classes?.wrap ?? styles.wrap}>
      <table
        class={props.classes?.table ?? styles.table}
        {...props.columns.attrs()}
        aria-label={props.label}
      >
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
    </div>
  );
}
