import { SEARCH_WORD_BREAK } from "./consts";

/** A stretch of a text and whether a search term hit it. */
export interface HighlightPart {
  text: string;
  hit: boolean;
}

/** The words of a search text, lower case, without empty ones. */
export function searchTerms(search: string): string[] {
  return search
    .toLowerCase()
    .split(SEARCH_WORD_BREAK)
    .filter((word) => word !== "");
}

/** Whether `text` holds every term (case does not matter); no term holds for every text. */
export function matchesAll(text: string, terms: string[]): boolean {
  const lower = text.toLowerCase();
  return terms.every((term) => lower.includes(term));
}

/** The first hit of any term at or after `from`: where it starts and how long it is, or `null`. */
function nextHit(lower: string, terms: string[], from: number): [number, number] | null {
  let best: [number, number] | null = null;
  for (const term of terms) {
    const at = lower.indexOf(term, from);
    if (at >= 0 && (best === null || at < best[0] || (at === best[0] && term.length > best[1]))) {
      best = [at, term.length];
    }
  }
  return best;
}

/** Cuts `text` into the stretches that a term hit and the stretches between them. */
export function highlightParts(text: string, terms: string[]): HighlightPart[] {
  const lower = text.toLowerCase();
  const parts: HighlightPart[] = [];
  let from = 0;
  for (let hit = nextHit(lower, terms, from); hit !== null; hit = nextHit(lower, terms, from)) {
    const [start, length] = hit;
    if (start > from) {
      parts.push({ text: text.slice(from, start), hit: false });
    }
    parts.push({ text: text.slice(start, start + length), hit: true });
    from = start + length;
  }
  if (from < text.length) {
    parts.push({ text: text.slice(from), hit: false });
  }
  return parts;
}
