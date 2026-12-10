import { describe, expect, it } from "vitest";
import { nameSortValue, splitName } from "./names";

describe("splitName", () => {
  it("cuts a qualified name at its last separator", () => {
    expect(splitName("Shop.Cart.AddItem")).toEqual({ short: "AddItem", owner: "Shop.Cart" });
    expect(splitName("shop::cart::add")).toEqual({ short: "add", owner: "shop::cart" });
  });

  it("gives a name without a separator no owner", () => {
    expect(splitName("zcl_x=>run")).toEqual({ short: "run", owner: "zcl_x" });
    expect(splitName("Money")).toEqual({ short: "Money", owner: "" });
  });

  it("sorts by the name of the symbol first", () => {
    expect(nameSortValue("Zeta.Alpha") < nameSortValue("Alpha.Beta")).toBe(true);
  });
});
