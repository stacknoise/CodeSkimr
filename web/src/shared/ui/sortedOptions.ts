import { currentLanguage } from "../i18n/i18n";
import { TEXT_COLLATION } from "../table/consts";

/** The dropdown rule (UI principle of 2026-11-28): the values of a dropdown are sorted
 * alphabetically by the text the user reads, in the language of the screen, without regard to
 * case and accents, with digits counted as numbers. A choice such as "All" stays in front of the
 * list and is not part of `items`. Exceptions need a reason in the code: a list ordered by time
 * (scans) or by a number (depths) keeps its own order. */
export function sortedOptions<Item>(items: readonly Item[], text: (item: Item) => string): Item[] {
  const language = currentLanguage();
  return [...items].sort((first, second) =>
    text(first).localeCompare(text(second), language, TEXT_COLLATION),
  );
}
