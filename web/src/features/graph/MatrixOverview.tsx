import { For, Show } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { BareButton } from "../../shared/ui/Button";
import { cx } from "../../shared/ui/cx";
import {
  HALF,
  MATRIX_OVERVIEW_SIZE,
  OVERVIEW_CELL,
  OVERVIEW_ORIGIN,
  VIEW_BOX_SEPARATOR,
} from "./consts";
import type { MatrixModel } from "./matrix";
import styles from "./Matrix.module.css";

/** The part of the grid that is on the screen, as shares of the whole grid (0 to 1). */
export interface Viewport {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** The filled cells of the matrix as points: column, row and whether it is a violation. */
function pointsOf(model: MatrixModel) {
  const at = new Map(model.modules.map((key, index) => [key, index]));
  return [...model.cells.values()].flatMap((line) =>
    [...line.values()].map((cell) => ({
      row: at.get(cell.from) ?? 0,
      column: at.get(cell.to) ?? 0,
      bad: cell.violation,
    })),
  );
}

/** Tells where in the overview a press was, as shares of its width and height. */
function jumpTo(event: MouseEvent, onJump: (x: number, y: number) => void): void {
  const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
  onJump((event.clientX - box.left) / box.width, (event.clientY - box.top) / box.height);
}

/** The points of the filled cells, violations in red. */
function Points(props: { model: MatrixModel }) {
  return (
    <For each={pointsOf(props.model)}>
      {(point) => (
        <rect
          x={point.column}
          y={point.row}
          width={OVERVIEW_CELL}
          height={OVERVIEW_CELL}
          class={cx(styles.overviewCell, point.bad && styles.overviewBad)}
        />
      )}
    </For>
  );
}

/** The cross lines of the rows and columns of the focus. */
function Marks(props: { model: MatrixModel; lines: readonly string[] }) {
  const size = () => Math.max(props.model.modules.length, 1);
  const at = (key: string) => props.model.modules.indexOf(key) + OVERVIEW_CELL * HALF;
  return (
    <For each={props.lines}>
      {(key) => (
        <>
          <line x1={0} x2={size()} y1={at(key)} y2={at(key)} class={styles.overviewMark} />
          <line y1={0} y2={size()} x1={at(key)} x2={at(key)} class={styles.overviewMark} />
        </>
      )}
    </For>
  );
}

/** The frame of the part of the grid that is on the screen. */
function Frame(props: { view: Viewport | null; size: number }) {
  return (
    <Show when={props.view}>
      {(view) => (
        <rect
          x={view().x * props.size}
          y={view().y * props.size}
          width={view().width * props.size}
          height={view().height * props.size}
          class={styles.overviewView}
        />
      )}
    </Show>
  );
}

/** The whole matrix as one small picture, with the part that is on the screen framed (mock 84), or with
 * the rows and columns of the focus marked (mock 86). A press on it moves the grid to that place. */
export function MatrixOverview(props: {
  model: MatrixModel;
  view: Viewport | null;
  lines: readonly string[];
  onJump: (x: number, y: number) => void;
}) {
  const size = () => Math.max(props.model.modules.length, 1);
  return (
    <BareButton
      class={styles.overview}
      title={t(I18N_KEYS.GRAPH_MATRIX_OVERVIEW)}
      aria-label={t(I18N_KEYS.GRAPH_MATRIX_OVERVIEW)}
      onClick={(event: MouseEvent) => {
        const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
        props.onJump(
          (event.clientX - box.left) / box.width,
          (event.clientY - box.top) / box.height,
        );
      }}
    >
      <svg
        width={MATRIX_OVERVIEW_SIZE}
        height={MATRIX_OVERVIEW_SIZE}
        viewBox={[OVERVIEW_ORIGIN, OVERVIEW_ORIGIN, size(), size()].join(VIEW_BOX_SEPARATOR)}
        aria-hidden="true"
      >
        <Points model={props.model} />
        <Marks model={props.model} lines={props.lines} />
        <Frame view={props.view} size={size()} />
      </svg>
    </BareButton>
  );
}
