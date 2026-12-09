import { describe, expect, it } from "vitest";
import { shortIn, splitPath } from "./PlacesTable";

describe("places table names", () => {
  it("splits a path into file name and folder", () => {
    expect(splitPath("src/Shop/Cart.cs")).toEqual({ file: "Cart.cs", folder: "src/Shop" });
    expect(splitPath("Cart.cs")).toEqual({ file: "Cart.cs", folder: "" });
  });

  it("drops the module in front of a symbol", () => {
    expect(shortIn("Shop.Checkout.Cart.Pay", "Shop.Checkout")).toBe("Cart.Pay");
    expect(shortIn("Other.Cart.Pay", "Shop.Checkout")).toBe("Pay");
    expect(shortIn("Shop.Checkout", "Shop.Checkout")).toBe("Checkout");
  });
});
