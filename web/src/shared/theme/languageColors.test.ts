import { beforeEach, describe, expect, it, vi } from "vitest";

async function fresh() {
  vi.resetModules();
  return import("./languageColors");
}

beforeEach(() => localStorage.clear());

describe("language colours", () => {
  it("has no colour until one is chosen, then keeps it", async () => {
    const colors = await fresh();
    expect(colors.languageColor("rust")).toBeUndefined();
    colors.setLanguageColor("rust", "#aa3300");
    expect(colors.languageColor("rust")).toBe("#aa3300");
    expect((await fresh()).languageColor("rust")).toBe("#aa3300");
  });

  it("ignores a value that is no hex colour", async () => {
    const colors = await fresh();
    colors.setLanguageColor("rust", "red");
    expect(colors.languageColor("rust")).toBeUndefined();
  });

  it("resets one language and all of them", async () => {
    const colors = await fresh();
    colors.setLanguageColor("rust", "#aa3300");
    colors.setLanguageColor("go", "#00aa33");
    colors.resetLanguageColor("rust");
    expect(colors.languageColor("rust")).toBeUndefined();
    expect(colors.languageColor("go")).toBe("#00aa33");
    colors.resetLanguageColors();
    expect(localStorage.getItem("codeskimr.language-colors")).toBeNull();
  });

  it("drops damaged storage", async () => {
    const colors = await fresh();
    expect(colors.parseLanguageColors("{")).toEqual({});
    expect(colors.parseLanguageColors('{"go":"#00aa33","c":5}')).toEqual({ go: "#00aa33" });
  });
});
