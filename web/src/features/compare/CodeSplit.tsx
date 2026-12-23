import { createMemo, createSignal, For } from "solid-js";
import { t } from "../../shared/i18n/i18n";
import { I18N_KEYS } from "../../shared/i18n/keys";
import { cx } from "../../shared/ui/cx";
import syntax from "../../shared/code/Syntax.module.css";
import type { Segment } from "../explorer/segments";
import { BareButton } from "../../shared/ui/Button";
import {
  GROUP_ROLE,
  KEY,
  PERCENT,
  ROW,
  ROW_ATTRIBUTE,
  SEPARATOR,
  SPLIT,
  SPLIT_VARIABLE,
} from "./consts";
import live from "../../shared/live/live.module.css";
import type { Mark } from "../../shared/live/changes";
import { liveMarks } from "./compare";
import { lineKey, SIDE, type Side } from "./liveCompare";
import { groupsOf, lineNumber, linePieces, viewRows } from "./rows";
import type { CompareAnswer, CompareRow, CompareSide } from "./types";
import { Heads } from "./Heads";
import styles from "./CompareScreen.module.css";

/** The colour class of a piece; plain code has none. */
const colourOf = (piece: Segment): string | undefined =>
  piece.tokenClass === null ? undefined : syntax[piece.tokenClass];

/** The class of a cell for the kind of its row: a line that is not on the other side is `removed`
 * on the left and `added` on the right; a changed row is `changed` on both. */
function toneOf(row: CompareRow, marks: boolean, isLeft: boolean): string | undefined {
  if (!marks || row.kind === ROW.equal) {
    return undefined;
  }
  if (row.kind === ROW.changed) {
    return styles.changed;
  }
  return (row.kind === ROW.removed) === isLeft ? styles[row.kind] : styles.empty;
}

/** One cell: the number of the line and its code, or an empty cell where the side has no line. */
function Cell(props: {
  side: CompareSide;
  pieces: Segment[][];
  index: number | null;
  tone: string | undefined;
  mark: Mark | undefined;
}) {
  const number = () => lineNumber(props.side, props.index);
  const line = () => (props.index === null ? undefined : props.side.lines[props.index]);
  return (
    <div
      class={cx(styles.cell, props.tone, props.mark && live[props.mark])}
      title={line()}
      data-mark={props.mark}
    >
      <span class={styles.number}>{number()}</span>
      <span class={styles.text}>
        <For each={props.index === null ? [] : (props.pieces[props.index] ?? [])}>
          {(piece) => <span class={colourOf(piece)}>{piece.text}</span>}
        </For>
      </span>
    </div>
  );
}

/** The mark of a line of a side, `undefined` for a cell without a line. */
const markOf = (side: Side, index: number | null): Mark | undefined =>
  index === null ? undefined : liveMarks.of(lineKey(side, index));

/** The rows as the browser lays them out: both sides in one row, so they stay aligned. */
function Rows(props: { answer: CompareAnswer; marks: boolean }) {
  const left = createMemo(() => linePieces(props.answer.left));
  const right = createMemo(() => linePieces(props.answer.right));
  const rows = createMemo(() => viewRows(props.answer));
  return (
    <For each={rows()}>
      {(row, index) => (
        <div class={styles.row} {...{ [ROW_ATTRIBUTE]: index() }}>
          <Cell
            side={props.answer.left}
            pieces={left()}
            index={row.left}
            tone={toneOf(row, props.marks, true)}
            mark={markOf(SIDE.left, row.left)}
          />
          <Cell
            side={props.answer.right}
            pieces={right()}
            index={row.right}
            tone={toneOf(row, props.marks, false)}
            mark={markOf(SIDE.right, row.right)}
          />
        </div>
      )}
    </For>
  );
}

/** The divider between the two sides: dragged with the mouse, moved with the arrow keys. */
function Divider(props: { split: number; onMove: (percent: number) => void; onStart: () => void }) {
  const move = (step: number) => props.onMove(props.split + step);
  return (
    <div
      class={styles.divider}
      style={{ left: `${props.split}%` }}
      role={SEPARATOR.role}
      aria-orientation={SEPARATOR.orientation}
      aria-valuenow={Math.round(props.split)}
      aria-label={t(I18N_KEYS.SYMBOLCOMPARE_DIVIDER)}
      tabIndex={0}
      onPointerDown={(event) => {
        props.onStart();
        event.preventDefault();
      }}
      onKeyDown={(event) => {
        if (event.key === KEY.left || event.key === KEY.right) {
          move(event.key === KEY.left ? -SPLIT.step : SPLIT.step);
          event.preventDefault();
        }
      }}
    />
  );
}

/** The overview at the right: a mark for every run of differing rows, coloured like the rows. */
function Minimap(props: { rows: readonly CompareRow[]; onJump: (group: number) => void }) {
  const total = () => Math.max(props.rows.length, 1);
  const groups = createMemo(() => groupsOf(props.rows));
  return (
    <div class={styles.minimap} role={GROUP_ROLE} aria-label={t(I18N_KEYS.SYMBOLCOMPARE_MINIMAP)}>
      <For each={groups()}>
        {(group, index) => (
          <BareButton
            aria-label={t(I18N_KEYS.SYMBOLCOMPARE_MINIMAP_MARK, {
              number: index() + 1,
              total: groups().length,
            })}
            class={cx(styles.mark, styles[group.kind])}
            style={{
              top: `${(group.start / total()) * PERCENT}%`,
              height: `${(group.length / total()) * PERCENT}%`,
            }}
            onClick={() => props.onJump(index())}
          />
        )}
      </For>
    </div>
  );
}

/** The code of both sides in aligned rows with a draggable divider and the overview of the
 * differences. `marks` turns the colours of the differences on and off. */
export function CodeSplit(props: {
  answer: CompareAnswer;
  marks: boolean;
  onJump: (group: number) => void;
}) {
  const [split, setSplit] = createSignal<number>(SPLIT.initial);
  const [dragging, setDragging] = createSignal(false);
  let box: HTMLDivElement | undefined;
  const clamp = (percent: number) => setSplit(Math.min(SPLIT.max, Math.max(SPLIT.min, percent)));
  const drag = (event: PointerEvent) => {
    const rect = box?.getBoundingClientRect();
    if (dragging() && rect !== undefined) {
      clamp(((event.clientX - rect.left) / rect.width) * PERCENT);
    }
  };
  return (
    <div
      ref={box}
      class={styles.split}
      style={{ [SPLIT_VARIABLE]: `${split()}%` }}
      onPointerMove={drag}
      onPointerUp={() => setDragging(false)}
      onPointerLeave={() => setDragging(false)}
    >
      <Heads answer={props.answer} />
      <div class={styles.rows}>
        <Rows answer={props.answer} marks={props.marks} />
      </div>
      <Divider split={split()} onMove={clamp} onStart={() => setDragging(true)} />
      <Minimap rows={viewRows(props.answer)} onJump={props.onJump} />
    </div>
  );
}
