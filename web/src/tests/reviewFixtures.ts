import { answer, serve } from "./commands";

/** An open item of a review, as `review.get` answers it, for the tests of the view. */
export const ITEM = {
  item: "symbol",
  kind: "method",
  name: "Shop.Cart.Pay",
  parameters: ["int count"],
  state: "open",
  freshness: "current",
  checked_at: null,
  note: null,
};

/** A review with those items. */
export function review(items: unknown[], checked = 0) {
  return {
    id: 4,
    name: "Checkout rework",
    base: 1,
    targets: [2],
    created: 1,
    updated: 1,
    progress: { total: items.length, checked, later: 0, changed_again: 0 },
    compared_with: 2,
    items,
  };
}

/** A second item, a method without parameters. */
export const OTHER = { ...ITEM, name: "Shop.Cart.Total", parameters: [] };

/** The levels of the two items: the first is high, with a hard reason; the second is routine. */
export const LEVELS = {
  review: 4,
  levels: [
    {
      kind: "method",
      name: "Shop.Cart.Pay",
      parameters: ["int count"],
      level: "high",
      usages_read: true,
      reasons: [{ reason: "layer_break", hard: true, count: null }],
    },
    {
      kind: "method",
      name: "Shop.Cart.Total",
      parameters: [],
      level: "routine",
      usages_read: false,
      reasons: [],
    },
  ],
};

/** Serves a review of the two items with their levels and the answer of a tick. */
export function serveWithLevels(
  items: unknown[] = [ITEM, OTHER],
  more: Record<string, () => Response> = {},
) {
  serve({
    ...more,
    "review.list": () => answer({ reviews: [review(items)] }),
    "review.get": () => answer(review(items)),
    "review.levels": () => answer(LEVELS),
    "review.set_state": () => answer({ review: 4, item: { ...ITEM, state: "checked" } }),
  });
}

/** The answer of `review.code_diff` for a method whose middle line changed. */
export const CODE = {
  available: true,
  reason: null,
  old: { path: "src/cart.ts", first_line: 10, truncated: false },
  new: { path: "src/cart.ts", first_line: 12, truncated: false },
  rows: [
    { kind: "equal", old: "pay() {", new: "pay() {" },
    { kind: "changed", old: "  charge(total);", new: "  charge(total, tax);" },
    { kind: "added", old: null, new: "  log(total);" },
  ],
};
