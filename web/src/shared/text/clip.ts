/** The end of a text, with a mark in front if the beginning was cut: the end of a path is what tells. */
export function clipStart(text: string, limit: number, mark: string): string {
  return text.length > limit ? mark + text.slice(text.length - limit + mark.length) : text;
}

/** The beginning of a text, with a mark at the end if the rest was cut. */
export function clipEnd(text: string, limit: number, mark: string): string {
  return text.length > limit ? text.slice(0, limit - mark.length) + mark : text;
}
