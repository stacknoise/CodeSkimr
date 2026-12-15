import { For, Show, type JSX } from "solid-js";
import { t, type MessageKey } from "../i18n/i18n";
import { ColumnGrip } from "./ColumnGrip";
import type { TableColumns } from "./columns";
import { COLUMN_ATTRIBUTE, COLUMN_NAME_ATTRIBUTE, PIXEL_UNIT } from "./consts";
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
      {...{ [COLUMN_ATTRIBUTE]: props.id, [COLUMN_NAME_ATTRIBUTE]: props.name }}
      class={`${styles.cell} ${props.class ?? ""}`}
      title={props.title ?? props.name}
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

/** The width of a column that has one: a column that was never shown has none yet. */
function columnStyle(width: number | undefined): JSX.CSSProperties {
  return width === undefined ? {} : { width: `${width}${PIXEL_UNIT}` };
}

/** The `colgroup` of a table with fixed widths: a width for every column, so a handle changes the
 * column it sits at and no other (as in every table that can be resized). Behind them stands a
 * column without a width, which takes what is left of the box; it is the column of buttons of a
 * table that has one. A table without one gets no such column and ends with its last column. A table that is wider than its box scrolls (`min-width`). */
export function ColumnWidths(props: { columns: TableColumns }) {
  return (
    <Show when={props.columns.fixed()}>
      <colgroup>
        <For each={props.columns.ids}>
          {(id) => <col style={columnStyle(props.columns.width(id))} />}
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
