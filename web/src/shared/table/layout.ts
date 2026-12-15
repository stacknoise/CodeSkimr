import { LAYOUT_FIELD, NO_LAYOUT } from "./consts";

/** Which columns of a table are shown and in which order. `order` holds every id of the table,
 * `hidden` the ids that are not shown. The first column is the name of a row: it stays first and
 * is always shown (docs/ui.md). */
export interface ColumnLayout {
  order: readonly string[];
  hidden: readonly string[];
}

/** The layout of a table that was never changed: the columns as the screen built them. */
export function defaultLayout(ids: readonly string[]): ColumnLayout {
  return { order: [...ids], hidden: [] };
}

/** Makes any layout one that fits the table: only known ids, each once, the first column first
 * and shown, ids that are missing (a column that was added later) behind the others. */
export function normalizeLayout(
  ids: readonly string[],
  wanted: { order?: readonly string[]; hidden?: readonly string[] },
): ColumnLayout {
  const [first, ...rest] = ids;
  if (first === undefined) {
    return defaultLayout(ids);
  }
  const known = (id: string) => rest.includes(id);
  const order = [...new Set((wanted.order ?? []).filter(known))];
  const full = [first, ...order, ...rest.filter((id) => !order.includes(id))];
  const hidden = [...new Set((wanted.hidden ?? []).filter(known))];
  return { order: full, hidden: full.filter((id) => hidden.includes(id)) };
}

/** Reads the stored layout; anything that is not a layout gives the default one. */
export function parseLayout(text: string | null, ids: readonly string[]): ColumnLayout {
  try {
    const raw: unknown = JSON.parse(text ?? NO_LAYOUT);
    const record = (typeof raw === "object" && raw !== null ? raw : {}) as Record<string, unknown>;
    const list = (value: unknown): string[] =>
      Array.isArray(value) ? value.filter((id): id is string => typeof id === "string") : [];
    return normalizeLayout(ids, {
      order: list(record[LAYOUT_FIELD.order]),
      hidden: list(record[LAYOUT_FIELD.hidden]),
    });
  } catch {
    return defaultLayout(ids);
  }
}

/** Whether the layout differs from the one the screen built. */
export function isChanged(ids: readonly string[], layout: ColumnLayout): boolean {
  return (
    layout.hidden.length > 0 ||
    layout.order.length !== ids.length ||
    layout.order.some((id, at) => id !== ids[at])
  );
}

/** The ids that are shown, in their order. */
export function shownIds(layout: ColumnLayout): string[] {
  return layout.order.filter((id) => !layout.hidden.includes(id));
}

/** Shows a hidden column or hides a shown one; the first column cannot be hidden. */
export function toggleColumn(
  ids: readonly string[],
  layout: ColumnLayout,
  id: string,
): ColumnLayout {
  const hidden = layout.hidden.includes(id)
    ? layout.hidden.filter((other) => other !== id)
    : [...layout.hidden, id];
  return normalizeLayout(ids, { order: layout.order, hidden });
}

/** Moves a column by `delta` places among the columns after the first one (which stays first). */
export function moveColumn(
  ids: readonly string[],
  layout: ColumnLayout,
  id: string,
  delta: number,
): ColumnLayout {
  const [first = "", ...movable] = layout.order;
  const from = movable.indexOf(id);
  const to = Math.min(Math.max(from + delta, 0), movable.length - 1);
  if (from < 0 || to === from) {
    return layout;
  }
  movable.splice(from, 1);
  movable.splice(to, 0, id);
  return normalizeLayout(ids, { order: [first, ...movable], hidden: layout.hidden });
}

/** Puts a column in front of another one (a drag onto a row); `before` is `null` for the end. */
export function placeColumn(
  ids: readonly string[],
  layout: ColumnLayout,
  id: string,
  before: string | null,
): ColumnLayout {
  const [first = "", ...movable] = layout.order;
  if (id === first || id === before || !movable.includes(id)) {
    return layout;
  }
  const rest = movable.filter((other) => other !== id);
  const at = before === null ? rest.length : rest.indexOf(before);
  // The first column is not a place to drop on: the column goes right behind it.
  rest.splice(before === first ? 0 : at < 0 ? rest.length : at, 0, id);
  return normalizeLayout(ids, { order: [first, ...rest], hidden: layout.hidden });
}

/** What the menu of the columns needs from a table: its layout and the ways to change it. */
export interface LayoutControl {
  ids: readonly string[];
  layout: () => ColumnLayout;
  toggle: (id: string) => void;
  move: (id: string, delta: number) => void;
  place: (id: string, before: string | null) => void;
  showAll: () => void;
  changed: () => boolean;
}
