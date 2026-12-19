import { createMemo } from "solid-js";
import { CodeLines, type LineLinks } from "../explain/CodeLines";
import { LINE_BREAK } from "./consts";
import { reviewCode } from "./review";
import type { CodeLine } from "./types";

/** The text of the lines that the server sent, joined as the explanation names its lines. */
const textOf = (lines: readonly string[]): string => lines.join(LINE_BREAK);

/** The code of a review, line by line with its numbers. It has the colours of the symbol if the
 * text that was sent is the one the colours were read for; otherwise it is plain (the file may have
 * changed since). `links` says which lines are marked and what a click does. */
export function ReviewCode(props: { lines: readonly CodeLine[]; links?: LineLinks }) {
  const answer = createMemo(() => {
    const texts = props.lines.map((line) => line.text);
    const first = props.lines[0]?.line ?? 1;
    const coloured = reviewCode();
    const same =
      coloured !== null &&
      coloured.first_line === first &&
      textOf(coloured.lines) === textOf(texts);
    return { lines: texts, tokens: same ? coloured.tokens : [], first_line: first };
  });
  return (
    <CodeLines
      answer={answer()}
      links={props.links ?? { on: () => false, head: () => false, pick: () => undefined }}
    />
  );
}
