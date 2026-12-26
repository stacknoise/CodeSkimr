import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

/** Reads the rule of a class from the style sheet of the timeline. */
function ruleOf(name: string): string {
  const css = readFileSync("src/features/change/Timeline.module.css", "utf8");
  return new RegExp(`\\n\\.${name} \\{([^}]*)\\}`).exec(css)?.[1] ?? "";
}

describe("the timeline of the target snapshots", () => {
  it("places every dot against its point, so that all of them sit on the line", () => {
    // A positioned button around the dot would become its reference, and the dot would sit
    // below the line, over its own label.
    expect(ruleOf("point")).toContain("position: relative");
    expect(ruleOf("pick")).not.toContain("position");
  });
});
