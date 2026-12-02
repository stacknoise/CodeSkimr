import { sortedWithTies, type SortState } from "../../shared/table/sort";
import { nameSortValue } from "../change/names";
import { PLACE_COLUMN } from "./consts";
import type { PatternPlace } from "./types";

/** The value of a place in a column; the name of the pattern is the text the user reads. */
function valueOf(patternText: (id: string) => string) {
  return (place: PatternPlace, column: string): string => {
    switch (column) {
      case PLACE_COLUMN.pattern:
        return patternText(place.pattern);
      case PLACE_COLUMN.symbol:
        return nameSortValue(place.qualified_name);
      case PLACE_COLUMN.role:
        return place.role;
      case PLACE_COLUMN.certainty:
        return place.certainty;
      default:
        return place.path;
    }
  };
}

/** The places in the order of the sort, equal ones by symbol; without a sort in the order of the
 * answer (pattern, then symbol). */
export function sortPlaces(
  places: readonly PatternPlace[],
  language: string,
  sort: SortState | null,
  patternText: (id: string) => string,
): PatternPlace[] {
  return sortedWithTies(
    places,
    sort,
    { valueOf: valueOf(patternText), tie: (place) => place.qualified_name, keepOrder: true },
    language,
  );
}
