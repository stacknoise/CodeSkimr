import { compareValues, type SortState } from "../../shared/table/sort";
import { FIGURE_COLUMN, FIGURE_DECIMALS, METRIC_LABEL, SIGN } from "./consts";
import type { CompareAnswer, Figure } from "./types";

/** One row of the table of key figures: the value of a metric on both sides. */
export interface FigureRow {
  id: string;
  left: number | null;
  right: number | null;
}

const valueOf = (figures: readonly Figure[], id: string): number | null =>
  figures.find((figure) => figure.kind === id)?.value ?? null;

/** The metrics both sides have, the known ones first in their order, then the others by id. A
 * place has no metrics, so the table is empty for it. */
export function figureRows(answer: CompareAnswer): FigureRow[] {
  const known = Object.keys(METRIC_LABEL);
  const present = new Set([
    ...answer.left.metrics.map((figure) => figure.kind),
    ...answer.right.metrics.map((figure) => figure.kind),
  ]);
  const ids = [
    ...known.filter((id) => present.has(id)),
    ...[...present].filter((id) => !known.includes(id)).sort(),
  ];
  return ids.map((id) => ({
    id,
    left: valueOf(answer.left.metrics, id),
    right: valueOf(answer.right.metrics, id),
  }));
}

/** The difference right minus left, `null` if one side has no value. */
export function difference(row: FigureRow): number | null {
  return row.left === null || row.right === null ? null : row.right - row.left;
}

/** A figure as text: whole numbers as they are, others with one decimal. */
export function figureText(value: number | null): string {
  if (value === null) {
    return "";
  }
  return Number.isInteger(value) ? String(value) : value.toFixed(FIGURE_DECIMALS);
}

/** A difference as text with its sign; `null` for a difference that is zero. */
export function differenceText(value: number | null): string | null {
  if (value === null || Math.abs(value) < Number.EPSILON) {
    return null;
  }
  const sign = value > 0 ? SIGN.plus : SIGN.minus;
  return sign + figureText(Math.abs(Number(value.toFixed(FIGURE_DECIMALS))));
}

/** The rows in the order a sort asks for; without a sort they keep their order. `label` gives the
 * text of a metric for the sort by figure. */
export function sortFigures(
  rows: readonly FigureRow[],
  sort: SortState | null,
  language: string,
  label: (id: string) => string,
): FigureRow[] {
  if (sort === null) {
    return [...rows];
  }
  const by = (row: FigureRow): string | number | null => {
    switch (sort.column) {
      case FIGURE_COLUMN.left:
        return row.left;
      case FIGURE_COLUMN.right:
        return row.right;
      case FIGURE_COLUMN.difference:
        return difference(row);
      default:
        return label(row.id);
    }
  };
  return [...rows].sort((a, b) => compareValues(by(a), by(b), sort.direction, language));
}
