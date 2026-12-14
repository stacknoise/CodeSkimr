import { createSignal } from "solid-js";
import type { SortState } from "../../shared/table/sort";
import { RENAME_COLUMN } from "./consts";

/** One row of a list of the dialog, with what its columns show. */
export interface ListRow {
  /** The qualified name of the symbol that holds the place; empty if there is none. */
  symbol: string;
  /** The qualified name of that symbol (its path); empty if there is none. */
  symbolPath: string;
  path: string;
  line: number;
  code: string;
  /** The text of the badge, which the column "Kind" sorts by. */
  kind: string;
}

const [sitesSort, setSitesSort] = createSignal<SortState | null>(null);
const [textsSort, setTextsSort] = createSignal<SortState | null>(null);

/** How the list of places is sorted; `null` keeps the order of the answer. */
export const RENAME_ORDER = {
  sites: [sitesSort, setSitesSort],
  texts: [textsSort, setTextsSort],
} as const;

/** What a column holds for a row, as it is shown. */
export function listValue(row: ListRow, column: string): string | number | null {
  const values: Record<string, string | number> = {
    [RENAME_COLUMN.symbol]: row.symbol,
    [RENAME_COLUMN.symbolPath]: row.symbolPath,
    [RENAME_COLUMN.file]: row.path,
    [RENAME_COLUMN.line]: row.line,
    [RENAME_COLUMN.code]: row.code,
    [RENAME_COLUMN.kind]: row.kind,
  };
  return values[column] ?? null;
}
