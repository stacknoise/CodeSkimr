// table-plain: a matrix whose order carries the meaning (layers, depth), not a list to sort or to widen (ADR 0192)
import { createEffect, createSignal, For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { moduleLabel } from "../../shared/i18n/moduleName";
import { BareButton } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import { CORNER_SPAN, MATRIX_STEPS, MATRIX_STRONG_FROM, SCOPE, SHARE_VAR } from "./consts";
import { cellAt, type MatrixCell, type MatrixGroup, type MatrixModel } from "./matrix";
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

/** One filled cell: a button with the number of uses, named in full for a screen reader. */
function Cell(props: {
  cell: MatrixCell;
  selected: boolean;
  dimmed: boolean;
  focusing: boolean;
  onSelect: (cell: MatrixCell) => void;
  onHover: (cell: MatrixCell | null) => void;
}) {
  let button: HTMLButtonElement | undefined;
  createEffect(() => {
    if (props.selected && props.focusing) {
      button?.focus();
    }
  });
  return (
    <BareButton
      ref={(element: HTMLButtonElement) => (button = element)}
      class={cx(cellClass(props.cell), props.selected && styles.picked, props.dimmed && styles.dim)}
      style={{ [SHARE_VAR]: String(props.cell.step / MATRIX_STEPS) }}
      aria-pressed={props.selected}
      aria-label={t(cellLabel(props.cell), {
        from: moduleLabel(props.cell.from),
        to: moduleLabel(props.cell.to),
        count: props.cell.count,
      })}
      onClick={() => props.onSelect(props.cell)}
      onMouseEnter={() => props.onHover(props.cell)}
      onMouseLeave={() => props.onHover(null)}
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
}

/** The heads of the columns: the corner and one rotated name per module. */
function ColumnHeads(props: {
  model: MatrixModel;
  matches: (name: string) => boolean;
  marked: (name: string) => boolean;
}) {
  return (
    <tr>
      <th scope={SCOPE.column} colspan={CORNER_SPAN} class={styles.corner}>
        {t(I18N_KEYS.GRAPH_MATRIX_CORNER)}
      </th>
      <For each={props.model.modules}>
        {(name) => (
          <th
            scope={SCOPE.column}
            class={cx(
              styles.columnHead,
              props.marked(name) && styles.markedHead,
              !props.matches(name) && styles.dim,
            )}
          >
            <span>{moduleLabel(name)}</span>
          </th>
        )}
      </For>
    </tr>
  );
}

type RowProps = MatrixGridProps & {
  from: string;
  group: MatrixGroup | undefined;
  marked: (name: string) => boolean;
  onHover: (cell: MatrixCell | null) => void;
};

/** The cells of one row. */
function RowCells(props: RowProps) {
  return (
    <For each={props.model.modules}>
      {(to) => (
        <td class={cx(styles.slot, props.from === to && styles.diagonal)}>
          <Show when={cellAt(props.model, props.from, to)}>
            {(cell) => (
              <Cell
                cell={cell()}
                selected={props.selected?.from === cell().from && props.selected?.to === cell().to}
                dimmed={!props.matches(props.from) && !props.matches(to)}
                focusing={props.focusing}
                onSelect={props.onSelect}
                onHover={props.onHover}
              />
            )}
          </Show>
        </td>
      )}
    </For>
  );
}

/** One row: the band of its layer (on the first row of a group), its head and its cells. */
function Row(props: RowProps) {
  return (
    <tr>
      <Show when={props.group}>
        {(group) => (
          <th scope={SCOPE.group} rowspan={group().size} class={styles.layer}>
            <GroupName group={group()} onCollapse={props.onCollapse} />
          </th>
        )}
      </Show>
      <th
        scope={SCOPE.row}
        class={cx(
          styles.rowHead,
          props.marked(props.from) && styles.markedHead,
          !props.matches(props.from) && styles.dim,
        )}
      >
        {moduleLabel(props.from)}
      </th>
      <RowCells {...props} />
    </tr>
  );
}

/** The grid itself: a table with the modules as row and column heads, the layers as a band at the left. */
export function MatrixGrid(props: MatrixGridProps) {
  const [hover, setHover] = createSignal<MatrixCell | null>(null);
  const marked = (name: string) => {
    const now = hover() ?? props.selected;
    return now !== null && (now.from === name || now.to === name);
  };
  return (
    <table class={styles.grid} aria-label={t(I18N_KEYS.GRAPH_MATRIX_ARIA)}>
      <thead>
        <ColumnHeads model={props.model} matches={props.matches} marked={marked} />
      </thead>
      <tbody>
        <For each={props.model.modules}>
          {(from, at) => (
            <Row
              {...props}
              from={from}
              group={props.model.groups.find((group) => group.start === at())}
              marked={marked}
              onHover={setHover}
            />
          )}
        </For>
      </tbody>
    </table>
  );
}
