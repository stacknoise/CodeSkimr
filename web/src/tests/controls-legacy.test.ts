// @vitest-environment node
import { describe, expect, it } from "vitest";
import { lintRules as rules } from "./lintFile";

describe("buttons and dropdowns come from shared/ui (issue #1201)", () => {
  it("refuses a raw button or dropdown in a new file", async () => {
    const flagged = await rules("src/features/demo/View.tsx", "export const a = <button />;\n");
    expect(flagged).toContain("no-restricted-syntax");
    const dropdown = await rules("src/features/demo/View.tsx", "export const a = <select />;\n");
    expect(dropdown).toContain("no-restricted-syntax");
  });

  it("lets the components of shared/ui draw them", async () => {
    expect(await rules("src/shared/ui/Button.tsx", "export const a = <button />;\n")).toEqual([]);
  });
});
