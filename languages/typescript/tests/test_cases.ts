import { Cart } from "./cart";

declare function describe(name: string, body: () => void): void;
declare function it(name: string, body: () => void): void;
declare function expect(value: unknown): { toBe(expected: unknown): void };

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
