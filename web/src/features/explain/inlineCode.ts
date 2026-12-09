import { INLINE_CODE_MARK } from "./consts";

/** A piece of an answer: plain text or a span that was wrapped in backticks. */
export interface InlinePiece {
  code: boolean;
  text: string;
}

/** A span between two marks, with at least one character inside and no mark in it. */
const SPAN = new RegExp(`${INLINE_CODE_MARK}([^${INLINE_CODE_MARK}]+)${INLINE_CODE_MARK}`, "g");

/**
 * Splits an answer at its inline backticks. A mark without a partner (e.g. while the answer is
 * still streaming) stays plain text.
 */
export function splitInlineCode(text: string): InlinePiece[] {
  const pieces: InlinePiece[] = [];
  let from = 0;
  for (const span of text.matchAll(SPAN)) {
    if (span.index > from) pieces.push({ code: false, text: text.slice(from, span.index) });
    pieces.push({ code: true, text: span[1] ?? "" });
    from = span.index + span[0].length;
  }
  if (from < text.length) pieces.push({ code: false, text: text.slice(from) });
  return pieces;
}
