import { filterOffered } from "./offered";
import { NONE, PREFIXES, SNIPPET_CLOSE, SNIPPET_OPEN, type Filter } from "./consts";

/** What the input asks for: a filter (from a prefix, else the chip) and the text to look for. */
export function parseQuery(raw: string, chip: Filter): { filter: Filter; text: string } {
  const found = PREFIXES.find(
    ({ filter, prefix }) => filterOffered(filter) && raw.startsWith(prefix),
  );
  if (found) {
    return { filter: found.filter, text: raw.slice(found.prefix.length).trim() };
  }
  return { filter: chip, text: raw.trim() };
}

/** A name split around the first place where the text occurs in it (any case). */
export function splitMatch(name: string, text: string): { pre: string; hit: string; post: string } {
  const at = text === "" ? NONE : name.toLowerCase().indexOf(text.toLowerCase());
  if (at === NONE) {
    return { pre: name, hit: "", post: "" };
  }
  return {
    pre: name.slice(0, at),
    hit: name.slice(at, at + text.length),
    post: name.slice(at + text.length),
  };
}

/** A piece of a snippet: plain text, and whether the server marked it as a word that was found. */
export interface SnippetPart {
  text: string;
  found: boolean;
}

/** The pieces of a snippet, cut at the marks of the server. A mark without its partner is
 * dropped, the text is kept; the pieces are only ever shown as text. */
export function snippetParts(snippet: string): SnippetPart[] {
  const parts: SnippetPart[] = [];
  let found = false;
  let text = "";
  const flush = () => {
    if (text !== "") {
      parts.push({ text, found });
      text = "";
    }
  };
  for (const char of snippet) {
    if (char === SNIPPET_OPEN || char === SNIPPET_CLOSE) {
      flush();
      found = char === SNIPPET_OPEN;
    } else {
      text += char;
    }
  }
  flush();
  return parts;
}
