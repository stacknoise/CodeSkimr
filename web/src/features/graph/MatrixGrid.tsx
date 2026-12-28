// table-plain: a matrix whose order carries the meaning (layers, depth), not a list to sort or to widen (ADR 0192)
import { createEffect, createSignal, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { BareButton, Button } from "../../shared/ui/Button";
import { Icon, type IconName } from "../../shared/ui/Icon";
import { cx } from "../../shared/ui/cx";
import {
  CORNER_SPAN,
  FOLD_ICON,
  GRID_TAG,
  HEAD_EXTRA_CHARS,
  INNER_CHARS,
  ITEM,
  MATRIX_HEAD_MAX_CHARS,
  MATRIX_NAME_MAX_CHARS,
  MATRIX_STEPS,
  MATRIX_STRONG_FROM,
  MATRIX_VARS,
  SCOPE,
  SHARE_VAR,
} from "./consts";
import live from "../../shared/live/live.module.css";
import type { Mark } from "../../shared/live/changes";
import { graphMarks } from "./graph";
import { linkKey } from "./liveGraph";
import {
  cellAt,
  isPeerGroup,
  largest,
  type MatrixCell,
  type MatrixGroup,
  type MatrixModel,
} from "./matrix";
import { HeadName } from "./MatrixHeads";
import styles from "./Matrix.module.css";

/** What a cell shows of its relation, as colour and frame; the number stays in the cell. */
function cellClass(cell: MatrixCell): string {
  return cx(
    styles.cell,
    cell.step >= MATRIX_STRONG_FROM && styles.strong,
    cell.violation && styles.violation,
    cell.cycle && styles.cycle,
  );
}

/** The text that names a cell for a screen reader: the kind is part of it, not only the colour. */
function cellLabel(cell: MatrixCell) {
  if (cell.violation) return I18N_KEYS.GRAPH_MATRIX_CELL_VIOLATION;
  return cell.cycle ? I18N_KEYS.GRAPH_MATRIX_CELL_CYCLE : I18N_KEYS.GRAPH_MATRIX_CELL;
}

/** The name of a layer at the left of its rows; a button that collapses the layer where that is offered. */
function GroupName(props: { group: MatrixGroup; onCollapse: ((layer: string) => void) | null }) {
  const layer = () => props.group.layer;
  return (
    <Show
      when={props.onCollapse && layer() !== null}
      fallback={<span>{groupName(props.group)}</span>}
    >
      <BareButton
        class={styles.collapse}
        title={t(I18N_KEYS.GRAPH_MATRIX_COLLAPSE)}
        onClick={() => props.onCollapse?.(layer() ?? "")}
      >
        {groupName(props.group)}
      </BareButton>
    </Show>
  );
}

/** The class of a mark, none for a cell the scan left alone. */
const markClass = (mark: Mark | undefined): string | undefined => (mark ? live[mark] : undefined);

/** One filled cell: a button with the number of uses, named in full for a screen reader. */
function Cell(props: {
  cell: MatrixCell;
  names: { from: string; to: string };
  selected: boolean;
  dimmed: boolean;
  focusing: boolean;
  onSelect: (cell: MatrixCell) => void;
}) {
  let button: HTMLButtonElement | undefined;
  const mark = () => graphMarks.of(linkKey(props.cell));
  createEffect(() => {
    if (props.selected && props.focusing) {
      button?.focus();
    }
  });
  return (
    <BareButton
      ref={(element: HTMLButtonElement) => (button = element)}
      class={cx(
        cellClass(props.cell),
        props.selected && styles.picked,
        props.dimmed && styles.dim,
        markClass(mark()),
      )}
      data-mark={mark()}
      style={{ [SHARE_VAR]: String(props.cell.step / MATRIX_STEPS) }}
      aria-pressed={props.selected}
      title={t(I18N_KEYS.GRAPH_MATRIX_CELL_TIP, { ...props.names, count: props.cell.count })}
      aria-label={t(cellLabel(props.cell), { ...props.names, count: props.cell.count })}
      onClick={() => props.onSelect(props.cell)}
    >
      {props.cell.count}
    </BareButton>
  );
}

/** The name of a group of modules: its layer, or a note that it has none. */
function groupName(group: MatrixGroup): string {
  return group.layer ?? t(I18N_KEYS.GRAPH_MATRIX_NO_LAYER);
}

export interface MatrixGridProps {
  model: MatrixModel;
  selected: MatrixCell | null;
  matches: (name: string) => boolean;
  focusing: boolean;
  onSelect: (cell: MatrixCell) => void;
  /** Collapses a layer; `null` where the matrix is too small for that. */
  onCollapse: ((layer: string) => void) | null;
  /** Opens or closes a folder. */
  onFold: (key: string) => void;
  /** Puts a module in the focus. */
  onFocus: (name: string) => void;
  /** Opens or closes all folders; `off` is the reason why that is not possible now, else `undefined`. */
  folds: { off: string | undefined; openAll: () => void; closeAll: () => void };
}

/** The row or column under the pointer; `null` outside the cells. */
interface Cross {
  row: string;
  column: string;
}

/** The longest text of the heads, in characters, as a CSS length for the grid. */
function headChars(model: MatrixModel, ofItem: (name: string) => number): number {
  return Math.min(MATRIX_HEAD_MAX_CHARS, largest(model.modules.map(ofItem), 1));
}

/** The sizes of the heads, taken from the longest name and path: the text is never cut by a fixed width. */
function gridVars(model: MatrixModel): Record<string, string> {
  const label = (key: string) =>
    (model.items.get(key)?.label.length ?? 0) + HEAD_EXTRA_CHARS + inner(key);
  const inner = (key: string) => (model.items.get(key)?.inner ? INNER_CHARS : 0);
  const path = (key: string) => model.items.get(key)?.path.length ?? 0;
  return {
    [MATRIX_VARS.nameChars]: String(
      Math.min(MATRIX_NAME_MAX_CHARS, largest(model.modules.map(label), 1)),
    ),
    [MATRIX_VARS.pathChars]: String(
      Math.min(MATRIX_NAME_MAX_CHARS, largest(model.modules.map(path), 1)),
    ),
    [MATRIX_VARS.headChars]: String(headChars(model, label)),
  };
}

/** The icon buttons in the corner that open or close all folders; greyed out with the reason where the
 * folders are not folded. */
function FoldTools(props: MatrixGridProps["folds"]) {
  const button = (icon: IconName, text: string, onClick: () => void) => (
    <Button
      icon
      disabled={props.off !== undefined}
      title={props.off ?? text}
      aria-label={text}
      onClick={onClick}
    >
      <Icon name={icon} />
    </Button>
  );
  return (
    <span class={styles.cornerTools}>
      {button(FOLD_ICON.open, t(I18N_KEYS.GRAPH_MATRIX_OPEN_ALL), props.openAll)}
      {button(FOLD_ICON.close, t(I18N_KEYS.GRAPH_MATRIX_CLOSE_ALL), props.closeAll)}
    </span>
  );
}

/** The heads of the columns: the corner and one rotated name per module or folder. */
function ColumnHeads(props: MatrixGridProps & { marked: (key: string) => boolean }) {
  return (
    <tr>
      <th scope={SCOPE.column} colspan={CORNER_SPAN} class={styles.corner}>
        {t(I18N_KEYS.GRAPH_MATRIX_CORNER)}
        <FoldTools {...props.folds} />
      </th>
      <For each={props.model.modules}>
        {(key) => (
          <th
            scope={SCOPE.column}
            class={cx(
              styles.columnHead,
              props.model.items.get(key)?.kind === ITEM.open && styles.openHead,
              props.marked(key) && styles.markedHead,
              !props.matches(key) && styles.dim,
            )}
          >
            <Show when={props.model.items.get(key)}>
              {(item) => <HeadName item={item()} onFold={props.onFold} onFocus={props.onFocus} />}
            </Show>
          </th>
        )}
      </For>
    </tr>
  );
}

type RowProps = MatrixGridProps & {
  from: string;
  group: MatrixGroup | undefined;
  /** The group starts below a group of the same row of the map. */
  peer: boolean;
  marked: (key: string) => boolean;
  cross: () => Cross | null;
};

/** The names of the two ends of a cell, as the full texts of the heads. */
function namesOf(model: MatrixModel, cell: MatrixCell) {
  return {
    from: model.items.get(cell.from)?.title ?? cell.from,
    to: model.items.get(cell.to)?.title ?? cell.to,
  };
}

/** The cells of one row; the row of an open folder is a band without cells. */
function RowCells(props: RowProps) {
  return (
    <For each={props.model.modules}>
      {(to) => (
        <td class={cx(styles.slot, props.from === to && styles.diagonal)}>
          <Show when={cellAt(props.model, props.from, to)}>
            {(cell) => (
              <Cell
                cell={cell()}
                names={namesOf(props.model, cell())}
                selected={props.selected?.from === cell().from && props.selected?.to === cell().to}
                dimmed={!props.matches(props.from) && !props.matches(to)}
                focusing={props.focusing}
                onSelect={props.onSelect}
              />
            )}
          </Show>
        </td>
      )}
    </For>
  );
}

/** The two heads of a row: the name, and the path in grey beside it. */
function RowHeads(props: RowProps) {
  const item = () => props.model.items.get(props.from);
  return (
    <Show when={item()}>
      {(one) => (
        <>
          <th
            scope={SCOPE.row}
            class={cx(
              styles.rowHead,
              one().indent && styles.indent,
              one().kind === ITEM.open && styles.openHead,
              props.marked(props.from) && styles.markedHead,
              !props.matches(props.from) && styles.dim,
            )}
          >
            <HeadName item={one()} onFold={props.onFold} onFocus={props.onFocus} />
          </th>
          <th
            class={cx(styles.pathHead, one().kind === ITEM.open && styles.openHead)}
            title={one().title}
          >
            {one().path}
          </th>
        </>
      )}
    </Show>
  );
}

/** Whether the row at `at` is the first of a group that is a peer of the group above it. */
function peerStart(model: MatrixModel, at: number): boolean {
  const index = model.groups.findIndex((group) => group.start === at);
  return index >= 0 && isPeerGroup(model, index);
}

/** One row: the band of its layer (on the first row of a group), its two heads and its cells. */
function Row(props: RowProps) {
  return (
    <tr
      data-row={props.from}
      class={cx(
        props.cross()?.row === props.from && styles.crossRow,
        props.peer && styles.peerStart,
        props.model.items.get(props.from)?.kind === ITEM.open && styles.openRow,
      )}
    >
      <Show when={props.group}>
        {(group) => (
          <th scope={SCOPE.group} rowspan={group().size} class={styles.layer}>
            <GroupName group={group()} onCollapse={props.onCollapse} />
          </th>
        )}
      </Show>
      <RowHeads {...props} />
      <RowCells {...props} />
    </tr>
  );
}

/** The row and the column under the pointer, found from the cell it is over. */
function crossAt(event: MouseEvent, model: MatrixModel): Cross | null {
  const cell = (event.target as Element).closest(GRID_TAG.cell);
  const row = cell?.parentElement;
  if (!cell || !row) return null;
  const heads = row.querySelectorAll(GRID_TAG.head).length;
  const column = model.modules[cell.cellIndex - heads];
  return column === undefined ? null : { row: (row as HTMLElement).dataset.row ?? "", column };
}

/** The marked heads: those of the cell under the pointer, else those of the selected cell. */
function markedBy(cross: Cross | null, selected: MatrixCell | null) {
  return (key: string) => {
    if (cross !== null) return cross.row === key || cross.column === key;
    return selected !== null && (selected.from === key || selected.to === key);
  };
}

/** The columns of the grid: the three of the heads, then one per module, tinted under the pointer. */
function Columns(props: { model: MatrixModel; cross: () => Cross | null }) {
  return (
    <colgroup>
      <col span={CORNER_SPAN} />
      <For each={props.model.modules}>
        {(key) => (
          <col
            class={cx(
              props.cross()?.column === key && styles.crossColumn,
              props.model.items.get(key)?.kind === ITEM.open && styles.openColumn,
            )}
          />
        )}
      </For>
    </colgroup>
  );
}

/** The grid itself: a table with the modules as row and column heads, the layers as a band at the left.
 * The heads stay in place while the grid scrolls (sticky, see Matrix.module.css). */
export function MatrixGrid(props: MatrixGridProps) {
  const [cross, setCross] = createSignal<Cross | null>(null);
  const marked = (key: string) => markedBy(cross(), props.selected)(key);
  return (
    <table
      class={styles.grid}
      data-plain=""
      style={gridVars(props.model)}
      aria-label={t(I18N_KEYS.GRAPH_MATRIX_ARIA)}
      onMouseOver={(event) => setCross(crossAt(event, props.model))}
      onMouseLeave={() => setCross(null)}
    >
      <Columns model={props.model} cross={cross} />
      <thead>
        <ColumnHeads {...props} marked={marked} />
      </thead>
      <tbody>
        <For each={props.model.modules}>
          {(from, at) => (
            <Row
              {...props}
              from={from}
              group={props.model.groups.find((group) => group.start === at())}
              peer={peerStart(props.model, at())}
              marked={marked}
              cross={cross}
            />
          )}
        </For>
      </tbody>
    </table>
  );
}
