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

  it(`a template title`, () => {
    expect(3).toBe(3);
  });

  it(`a title with ${"substitution"}`, () => {
    expect(4).toBe(4);
  });

  it.each([1, 2])("table case %i", (n) => {
    expect(n).toBe(n);
  });

  it("has no body to name", helper);
});

describe("Wallet", () => {
  it("adds up the items", () => {
    expect(5).toBe(5);
  });

  describe.skip("nested", () => {
    it("adds up the items", () => {
      expect(6).toBe(6);
    });
  });
});
