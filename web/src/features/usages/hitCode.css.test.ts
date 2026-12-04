import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { SRC } from "../../tests/sourceFiles";

const CSS = readFileSync(join(SRC, "features/usages/HitList.module.css"), "utf8");

/** The text of one rule of the style file, by its selector. */
function rule(selector: string): string {
  const match = new RegExp(`^${selector.replace(".", "\\.")} \\{([^}]*)\\}`, "m").exec(CSS);
  return match?.[1] ?? "";
}

describe("the code column of the hit list", () => {
  it("breaks a long line instead of cutting it with an ellipsis", () => {
    const code = rule(".code");
    expect(code).toContain("white-space: pre-wrap");
    expect(code).toContain("overflow-wrap: anywhere");
    expect(code).not.toContain("text-overflow");
    expect(code).not.toContain("overflow: hidden");
  });
});
