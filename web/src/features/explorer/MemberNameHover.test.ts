import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

/** The rule of a selector in a style sheet, without its braces. */
function rule(sheet: string, selector: string): string {
  const start = sheet.indexOf(`${selector} {`);
  expect(start, `rule ${selector}`).toBeGreaterThanOrEqual(0);
  return sheet.slice(start, sheet.indexOf("}", start));
}

describe("the name of a member in the explorer table", () => {
  it("is underlined while the mouse is on it, like every name in the other lists", () => {
    const sheet = readFileSync("src/features/explorer/MemberTable.module.css", "utf8");
    expect(rule(sheet, ".pick:hover .pickName")).toContain("text-decoration: underline");
  });

  it("does not hit every span of the button, such as the kind badge", () => {
    const sheet = readFileSync("src/features/explorer/MemberTable.module.css", "utf8");
    expect(sheet).not.toMatch(/\.pick:hover span\s*\{/);
  });
});
