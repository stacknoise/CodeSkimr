import { describe, expect, it } from "vitest";
import { moduleLabel } from "../../shared/i18n/moduleName";
import { ambiguousShorts, shortLabel } from "./QualifiedName";

describe("short names", () => {
  it("cuts a qualified name to its last part", () => {
    expect(shortLabel("frontend.src.views.history-model.HistoryLookups")).toBe("HistoryLookups");
    expect(shortLabel("Shop")).toBe("Shop");
  });

  it("keeps a name that has no path whole, the root module too", () => {
    expect(shortLabel("(root)")).toBe(moduleLabel("(root)"));
  });

  it("finds the names that a short name would not tell apart", () => {
    const found = ambiguousShorts(["a.views.index", "a.i18n.index", "a.i18n.format"]);
    expect([...found].sort()).toEqual(["a.i18n.index", "a.views.index"]);
  });
});
