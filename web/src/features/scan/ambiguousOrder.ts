import { AMBIGUOUS_COLUMN, TIE_SEPARATOR } from "./consts";
import type { AmbiguousPlace } from "./types";

/** The value of a place in a column. */
function valueOf(place: AmbiguousPlace, column: string): string | number {
  switch (column) {
    case AMBIGUOUS_COLUMN.line:
      return place.line;
    case AMBIGUOUS_COLUMN.symbol:
      return place.from.qualified_name;
    case AMBIGUOUS_COLUMN.candidates:
      return place.candidates.length;
    default:
      return place.path;
  }
}

/** How the places are ordered: equal ones by file and line; without a sort in the order the
 * server sends them in. */
export const PLACE_ORDER = {
  valueOf,
  tie: (place: AmbiguousPlace) => [place.path, place.line].join(TIE_SEPARATOR),
  keepOrder: true,
};
