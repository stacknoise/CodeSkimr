import { Cart } from "./cart.js";

describe("Cart", () => {
  it("adds up the items", () => {
    const cart = new Cart();
    cart.add(1);
    expect(cart.total()).toBe(1);
  });

  it.skip("is not run", () => {
    expect(1).toBe(1);
  });

  test("a named function body", function () {
    expect(2).toBe(2);
  });

  it("has no body to name", helper);
});
