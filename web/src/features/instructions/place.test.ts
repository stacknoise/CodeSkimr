import { afterEach, describe, expect, it } from "vitest";
import { hasInstruction, placeOfSymbol } from "./place";
import { resetInstructions } from "./store";

describe("the place of a symbol", () => {
  it("names the symbol, its file and the module the server named", () => {
    expect(placeOfSymbol("A.B.T.Run", "A.B", "src/T.cs")).toEqual({
      symbol: "A.B.T.Run",
      path: "src/T.cs",
      module: "A.B",
    });
  });

  it("leaves the module out for a symbol that has none", () => {
    expect(placeOfSymbol("T", undefined, "T.cs")).toEqual({ symbol: "T", path: "T.cs" });
  });
});

describe("the dot of a row", () => {
  afterEach(resetInstructions);

  it("is off without a row and without a list", () => {
    expect(hasInstruction(null)).toBe(false);
    expect(hasInstruction({ kind: "class", name: "A.B" })).toBe(false);
  });
});
