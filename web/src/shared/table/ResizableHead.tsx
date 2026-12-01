import { For, Show, type JSX } from "solid-js";
import { t, type MessageKey } from "../i18n/i18n";
import { ColumnGrip } from "./ColumnGrip";
import type { TableColumns } from "./columns";
import { COLUMN_ATTRIBUTE, PIXEL_UNIT } from "./consts";
import styles from "./ResizableHead.module.css";

/** A head cell with the handle on its right edge. */
export function ResizableTh(props: {
  columns: TableColumns;
  id: string;
  name: string;
  class?: string | undefined;
  title?: string | undefined;
  sort?: JSX.HTMLAttributes<HTMLTableCellElement>["aria-sort"] | undefined;
  children: JSX.Element;
}) {
  return (
    <th
      {...{ [COLUMN_ATTRIBUTE]: props.id }}
      class={`${styles.cell} ${props.class ?? ""}`}
      title={props.title}
      aria-sort={props.sort}
    >
      {props.children}
      <ColumnGrip
        width={props.columns.column(props.id)}
        name={props.name}
        before={props.columns.freeze}
      />
    </th>
  );
}

/** The `colgroup` of a table with fixed widths: a width for every column but the last, which takes
 * what is left of the table, so the table never ends in an empty column. A table with a column of
 * buttons after the resizable ones gives every resizable column its width, so the handle of the
 * last of them moves its column too; the column of buttons takes what is left (at least its own
 * width, see `createTableColumns`). Widening the last column
 * widens the table (`min-width`), so it can still be resized. */
export function ColumnWidths(props: { columns: TableColumns }) {
  return (
    <Show when={props.columns.fixed()}>
      <colgroup>
        <For each={props.columns.ids}>
          {(id, index) => (
            <col
              style={
                index() === props.columns.ids.length - 1 && !props.columns.actionColumn
                  ? {}
                  : { width: `${props.columns.width(id)}${PIXEL_UNIT}` }
              }
            />
          )}
        </For>
        <Show when={props.columns.actionColumn}>
          <col />
        </Show>
      </colgroup>
    </Show>
  );
}

/** The head row of a table with resizable columns: one cell per column with its label. */
export function HeadRow(props: {
  columns: TableColumns;
  heads: readonly { id: string; label: MessageKey; number?: boolean }[];
  /** The class of a head cell whose column holds numbers. */
  numberClass?: string | undefined;
}) {
  return (
    <tr>
      <For each={props.heads}>
        {(column) => (
          <ResizableTh
            columns={props.columns}
            id={column.id}
            name={t(column.label)}
            class={column.number ? props.numberClass : undefined}
          >
            {t(column.label)}
          </ResizableTh>
        )}
      </For>
    </tr>
  );
}
