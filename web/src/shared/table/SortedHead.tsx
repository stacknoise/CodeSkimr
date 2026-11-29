import type { MessageKey } from "../i18n/i18n";
import type { TableColumns } from "./columns";
import { ColumnWidths } from "./ResizableHead";
import type { SortState } from "./sort";
import { SortHeads } from "./SortHeads";

/** The `colgroup` and the head of a table whose columns sort and have a handle for their width: put
 * it inside the `table`, before the `tbody`. */
export function SortedHead(props: {
  columns: TableColumns;
  heads: readonly { id: string; label: MessageKey; number?: boolean }[];
  order: { sort: () => SortState | null; setSort: (next: SortState | null) => void };
  /** The class of a head cell whose column holds numbers. */
  numberClass?: string | undefined;
}) {
  return (
    <>
      <ColumnWidths columns={props.columns} />
      <thead>
        <SortHeads
          columns={props.columns}
          heads={props.heads}
          sort={props.order.sort()}
          onSort={props.order.setSort}
          numberClass={props.numberClass}
        />
      </thead>
    </>
  );
}
