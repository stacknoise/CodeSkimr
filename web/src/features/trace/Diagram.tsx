import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import { BareButton } from "../../shared/ui/Button";
import { COLUMN, HEADING_ROWS, LAYER_ARROW, STATUS } from "./consts";
import { frameLayers } from "./diagramState";
import { isFound, listOrder } from "./frames";
import type { TraceFrame } from "./types";
import styles from "./TraceScreen.module.css";

/** The column of a frame: the layer of its symbol, or the group of frames that have none. */
export function columnOf(frame: TraceFrame, layers: ReadonlyMap<number, string | null>): string {
  if (frame.status === STATUS.outside) {
    return COLUMN.outside;
  }
  if (frame.status === STATUS.notFound) {
    return COLUMN.missing;
  }
  return layers.get(frame.index) ?? COLUMN.none;
}

/** The columns in the order the way meets them, from the entry to the failure. */
export function columnsOf(
  frames: readonly TraceFrame[],
  layers: ReadonlyMap<number, string | null>,
): string[] {
  return [...new Set(listOrder(frames).map((frame) => columnOf(frame, layers)))];
}

const COLUMN_TEXT: Record<string, () => string> = {
  [COLUMN.none]: () => t(I18N_KEYS.TRACE_COLUMN_NONE),
  [COLUMN.outside]: () => t(I18N_KEYS.TRACE_COLUMN_OUTSIDE),
  [COLUMN.missing]: () => t(I18N_KEYS.TRACE_COLUMN_MISSING),
};

const columnName = (column: string): string => COLUMN_TEXT[column]?.() ?? column;

/** The layers of the project the way crosses, in order: "Api → Application → Domain". */
function crossing(columns: readonly string[]): string[] {
  return columns.filter((column) => COLUMN_TEXT[column] === undefined);
}

function Step(props: {
  frame: TraceFrame;
  number: number;
  origin: boolean;
  on: boolean;
  onPick: () => void;
}) {
  return (
    <BareButton
      class={cx(
        styles.step,
        props.on && styles.on,
        props.origin && styles.origin,
        !isFound(props.frame) && styles.dim,
      )}
      aria-current={props.on || undefined}
      onClick={props.onPick}
    >
      <span class={styles.number}>{props.number}</span>
      <span class={styles.names}>
        <span class={styles.name}>{props.frame.symbol?.name ?? props.frame.name}</span>
        <Show when={props.frame.line !== null}>
          <span class={styles.where}>
            {t(I18N_KEYS.TRACE_DIAGRAM_LINE, { line: props.frame.line ?? "" })}
          </span>
        </Show>
      </span>
    </BareButton>
  );
}

/** The way of the error sorted into columns by layer (mock 155b): one row per step from the entry
 * to the failure, so the order of the calls reads from the top down and the layers it crosses read
 * from the left to the right. A click on a step shows its frame. The mock draws arrows between the
 * boxes; here the numbers carry the order. */
/** One step in the cell of its column and its own row. */
function Cell(props: {
  frame: TraceFrame;
  at: number;
  column: number;
  origin: number | null;
  selected: number | null;
  onPick: (index: number) => void;
}) {
  return (
    <div
      class={styles.cell}
      style={{ "grid-column": props.column, "grid-row": props.at + HEADING_ROWS }}
    >
      <Step
        frame={props.frame}
        number={props.frame.index + 1}
        origin={props.frame.index === props.origin}
        on={props.frame.index === props.selected}
        onPick={() => props.onPick(props.frame.index)}
      />
    </div>
  );
}

/** The way of the error sorted into columns by layer (mock 155b): one row per step from the entry
 * to the failure, so the order of the calls reads from the top down and the layers it crosses read
 * from the left to the right. A click on a step shows its frame. The mock draws arrows between the
 * boxes; here the numbers carry the order. */
export function Diagram(props: {
  frames: readonly TraceFrame[];
  selected: number | null;
  origin: number | null;
  onPick: (index: number) => void;
}) {
  const columns = () => columnsOf(props.frames, frameLayers());
  return (
    <section class={styles.card} aria-label={t(I18N_KEYS.TRACE_DIAGRAM_LABEL)}>
      <p class={styles.note}>
        {t(I18N_KEYS.TRACE_DIAGRAM_LAYERS, { layers: crossing(columns()).join(LAYER_ARROW) })}
      </p>
      <div class={styles.diagram} style={{ "--columns": columns().length }}>
        <For each={columns()}>
          {(column) => <h3 class={styles.column}>{columnName(column)}</h3>}
        </For>
        <For each={listOrder(props.frames)}>
          {(frame, at) => (
            <Cell
              frame={frame}
              at={at()}
              column={columns().indexOf(columnOf(frame, frameLayers())) + 1}
              origin={props.origin}
              selected={props.selected}
              onPick={props.onPick}
            />
          )}
        </For>
      </div>
      <p class={styles.note}>{t(I18N_KEYS.TRACE_DIAGRAM_NOTE)}</p>
    </section>
  );
}
