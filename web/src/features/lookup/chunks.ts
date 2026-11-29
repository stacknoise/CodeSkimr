import { LINE_BREAK } from "./consts";

/** Cuts code into stretches of whole lines that are at most `limit` characters long, so that each
 * can be coloured (the server colours pieces of limited size). A single line longer than the limit
 * is a stretch of its own, and stays plain. Joining the stretches with a line break gives the code
 * back. */
export function chunksOf(text: string, limit: number): string[] {
  const chunks: string[] = [];
  let current: string[] = [];
  let length = 0;
  for (const line of text.split(LINE_BREAK)) {
    const added = length + line.length + LINE_BREAK.length;
    if (current.length > 0 && added > limit) {
      chunks.push(current.join(LINE_BREAK));
      current = [];
      length = 0;
    }
    current.push(line);
    length += line.length + LINE_BREAK.length;
  }
  chunks.push(current.join(LINE_BREAK));
  return chunks;
}
