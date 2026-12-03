import { afterEach, describe, expect, it } from "vitest";
import { hasInstruction, moduleOfSymbol, placeOfSymbol } from "./place";
import { resetInstructions } from "./store";

describe("the place of a symbol", () => {
  it("takes the module as the name without its last part", () => {
    expect(moduleOfSymbol("Shop.Orders.OrderService")).toBe("Shop.Orders");
    expect(moduleOfSymbol("Service")).toBeUndefined();
  });

  it("names the symbol, its file and the module of the type it belongs to", () => {
    expect(placeOfSymbol("A.B.T.Run", "A.B.T", "src/T.cs")).toEqual({
      symbol: "A.B.T.Run",
      path: "src/T.cs",
      module: "A.B",
    });
  });

  it("leaves the module out for a name of one part", () => {
    expect(placeOfSymbol("T", "T", "T.cs")).toEqual({ symbol: "T", path: "T.cs" });
  });
});

describe("the dot of a row", () => {
  afterEach(resetInstructions);

  it("is off without a row and without a list", () => {
    expect(hasInstruction(null)).toBe(false);
    expect(hasInstruction({ kind: "class", name: "A.B" })).toBe(false);
  });
});
