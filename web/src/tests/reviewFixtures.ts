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
