import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { SRC } from "../../tests/sourceFiles";

/** The rule of `app/global.css` that caps a cell of a table that still sizes itself. */
const RULE = /table:not\(\[data-fixed\]\) td\s*\{([^}]*)\}/;

describe("first width of a column", () => {
  it("is capped, so a very long cell cannot push the other columns out of the box", () => {
    const css = readFileSync(`${SRC}/app/global.css`, "utf8");
    const body = RULE.exec(css)?.[1] ?? "";
    expect(body).toMatch(/max-width:\s*28rem/);
    expect(body).toMatch(/overflow:\s*hidden/);
  });
});
