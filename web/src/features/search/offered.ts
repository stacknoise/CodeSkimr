import { onExportPage } from "../../shared/ui/exportPage";
import { CHIPS, FILTER, type Filter } from "./consts";

/** The filters that an exported page can answer: the file only holds names of types and members. */
const EXPORT_FILTERS: readonly Filter[] = [FILTER.all, FILTER.types, FILTER.members];

/** Whether the search offers this filter on the page at hand (the export offers fewer). */
export function filterOffered(filter: Filter): boolean {
  return !onExportPage() || EXPORT_FILTERS.includes(filter);
}

/** The chips that the page shows under the input. */
export function offeredChips(): typeof CHIPS {
  return CHIPS.filter((chip) => filterOffered(chip.filter));
}
