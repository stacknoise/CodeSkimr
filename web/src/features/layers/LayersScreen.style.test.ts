import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const read = (path: string) => readFileSync(new URL(path, import.meta.url), "utf8");
const TOKENS = read("../../shared/theme/tokens.css");
const STYLE = read("./LayersScreen.module.css");

describe("style of the layer editor", () => {
  it("uses only spacing tokens that exist (an unknown one voids the whole declaration)", () => {
    const used = [...STYLE.matchAll(/var\((--space-\d+)\)/g)].map((match) => match[1] ?? "");
    const missing = used.filter((name) => !TOKENS.includes(`${name}:`));
    expect(missing).toEqual([]);
  });

  it("indents a row of the namespace tree by its depth", () => {
    expect(STYLE).toMatch(
      /\.row \{[^}]*padding: 0 0 0 calc\(var\(--depth, 0\) \* var\(--space-16\)\)/,
    );
  });
});
