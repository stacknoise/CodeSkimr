import { createMemo, For } from "solid-js";
import syntax from "../../shared/code/Syntax.module.css";
import { cx } from "../../shared/ui/cx";
import type { Segment } from "../explorer/segments";
import { ATTRIBUTE } from "./consts";
import { linePieces } from "./link";
import type { ExplainAnswer } from "./types";
import styles from "./Explain.module.css";

/** The colour class of a piece; plain code has none. */
const colourOf = (piece: Segment): string | undefined =>
  piece.tokenClass === null ? undefined : syntax[piece.tokenClass];

/** The text of one line in the colours of its tokens. */
function Pieces(props: { line: Segment[] }) {
  return (
    <span class={styles.text}>
      <For each={props.line}>{(piece) => <span class={colourOf(piece)}>{piece.text}</span>}</For>
    </span>
  );
}

/** How a view marks lines of the code and reacts to a click on one. */
export interface LineLinks {
  /** Whether the line (counted from 1 in the file) is marked. */
  on: (line: number) => boolean;
  /** Whether the line is the head of a marked block and stays stronger than the rest. */
  head: (line: number) => boolean;
  /** A click on the line. */
  pick: (line: number) => void;
}

/** The code of the symbol, line by line; `links` says which lines are marked and what a click on
 * a line does. */
export function CodeLines(props: {
  answer: Pick<ExplainAnswer, "lines" | "tokens" | "first_line">;
  links: LineLinks;
}) {
  const pieces = createMemo(() => linePieces(props.answer.lines, props.answer.tokens));
  return (
    <div class={styles.code}>
      <For each={pieces()}>
        {(line, index) => {
          const number = () => props.answer.first_line + index();
          return (
            <div
              class={cx(
                styles.line,
                props.links.on(number()) && styles.lineOn,
                props.links.head(number()) && styles.lineHead,
              )}
              {...{ [ATTRIBUTE.line]: number() }}
              onClick={() => props.links.pick(number())}
            >
              <span class={styles.number}>{number()}</span>
              <Pieces line={line} />
            </div>
          );
        }}
      </For>
    </div>
  );
}
