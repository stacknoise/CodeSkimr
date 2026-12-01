import { I18N_KEYS } from "../../shared/i18n/keys";
import { sortedBy, type SortState } from "../../shared/table/sort";
import { SUGGEST_COLUMN, SUGGEST_LIST_SEPARATOR } from "./consts";
import type { SuggestedLayer } from "./types";

/** The heads of the table of a suggestion, in the order of its columns. */
export const SUGGEST_HEADS = [
  { id: SUGGEST_COLUMN.layer, label: I18N_KEYS.LAYERS_SUGGEST_COL_LAYER },
  { id: SUGGEST_COLUMN.namespaces, label: I18N_KEYS.LAYERS_SUGGEST_COL_NAMESPACES },
  { id: SUGGEST_COLUMN.mayUse, label: I18N_KEYS.LAYERS_SUGGEST_COL_MAY_USE },
  { id: SUGGEST_COLUMN.certainty, label: I18N_KEYS.LAYERS_SUGGEST_COL_CERTAINTY },
] as const;

function valueOf(layer: SuggestedLayer, column: string): string | number {
  switch (column) {
    case SUGGEST_COLUMN.namespaces:
      return layer.namespaces.join(SUGGEST_LIST_SEPARATOR);
    case SUGGEST_COLUMN.mayUse:
      return layer.may_use.join(SUGGEST_LIST_SEPARATOR);
    case SUGGEST_COLUMN.certainty:
      return layer.back_references;
    default:
      return layer.name;
  }
}

/** The layers in the order of the sort; without one, lowest layer first as the server sends them. */
export function sortSuggested(
  layers: readonly SuggestedLayer[],
  language: string,
  sort: SortState | null,
): SuggestedLayer[] {
  return sortedBy(layers, sort, valueOf, language);
}

/** The layers of a suggestion as the editor and `layers.set` take them. */
export function asEntries(layers: readonly SuggestedLayer[]) {
  return layers.map((layer) => ({
    name: layer.name,
    namespaces: [...layer.namespaces],
    may_use: [...layer.may_use],
  }));
}
