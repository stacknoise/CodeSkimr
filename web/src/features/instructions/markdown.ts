import { BLOCK, FENCE, HEADING_GROUP, HEADING_PATTERN, ITEM_PATTERN, NEWLINE } from "./consts";

/** A block of a text of an instruction, as the preview draws it. */
export type Block =
  | { kind: "heading"; level: number; text: string }
  | { kind: "code"; text: string }
  | { kind: "list"; items: string[] }
  | { kind: "paragraph"; text: string };

/** The lines of a fenced block of code that starts at `start` (the line with the opening fence),
 * and the index of the line after the closing fence. A fence that is never closed runs to the end. */
function fenced(lines: readonly string[], start: number): { text: string; next: number } {
  let end = start + 1;
  while (end < lines.length && !(lines[end] ?? "").startsWith(FENCE)) {
    end += 1;
  }
  return { text: lines.slice(start + 1, end).join(NEWLINE), next: end + 1 };
}

/** The items of a list that starts at `start`, and the index of the line after it. */
function listed(lines: readonly string[], start: number): { items: string[]; next: number } {
  const items: string[] = [];
  let at = start;
  for (let match = ITEM_PATTERN.exec(lines[at] ?? ""); match !== null;) {
    items.push(match[1] ?? "");
    at += 1;
    match = ITEM_PATTERN.exec(lines[at] ?? "");
  }
  return { items, next: at };
}

/** Whether a line starts a block of its own and so ends a paragraph. */
function startsBlock(line: string): boolean {
  return line.startsWith(FENCE) || HEADING_PATTERN.test(line) || ITEM_PATTERN.test(line);
}

/** The lines of a paragraph that starts at `start`, and the index of the line after it. */
function paragraph(lines: readonly string[], start: number): { text: string; next: number } {
  let end = start;
  while (end < lines.length && (lines[end] ?? "").trim() !== "" && !startsBlock(lines[end] ?? "")) {
    end += 1;
  }
  const last = Math.max(end, start + 1);
  return { text: lines.slice(start, last).join(NEWLINE), next: last };
}

/** The block that starts at line `at` and the index of the line after it. A blank line has none. */
function blockAt(lines: readonly string[], at: number): { block: Block | null; next: number } {
  const line = lines[at] ?? "";
  const heading = HEADING_PATTERN.exec(line);
  if (line.trim() === "") {
    return { block: null, next: at + 1 };
  }
  if (line.startsWith(FENCE)) {
    const code = fenced(lines, at);
    return { block: { kind: BLOCK.code, text: code.text }, next: code.next };
  }
  if (heading !== null) {
    const level = (heading.groups?.[HEADING_GROUP.marks] ?? "").length;
    const text = heading.groups?.[HEADING_GROUP.text] ?? "";
    return { block: { kind: BLOCK.heading, level, text }, next: at + 1 };
  }
  if (ITEM_PATTERN.test(line)) {
    const list = listed(lines, at);
    return { block: { kind: BLOCK.list, items: list.items }, next: list.next };
  }
  const text = paragraph(lines, at);
  return { block: { kind: BLOCK.paragraph, text: text.text }, next: text.next };
}

/** Splits a text of an instruction into the blocks of the small Markdown subset that the preview
 * draws: headings, fenced code, lists and paragraphs. Nothing in it is read as HTML. */
export function parseBlocks(text: string): Block[] {
  const lines = text.split(NEWLINE);
  const blocks: Block[] = [];
  for (let at = 0; at < lines.length;) {
    const found = blockAt(lines, at);
    if (found.block !== null) {
      blocks.push(found.block);
    }
    at = found.next;
  }
  return blocks;
}
