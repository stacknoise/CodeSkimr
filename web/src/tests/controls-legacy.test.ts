// @vitest-environment node
import { resolve } from "node:path";
import { ESLint } from "eslint";
import { describe, expect, it } from "vitest";

const WEB_DIR = resolve(import.meta.dirname, "../..");

/** Lints `code` as the file `file`, with the config that CI uses; the rule ids that came up. */
async function rules(file: string, code: string): Promise<string[]> {
  const eslint = new ESLint({
    overrideConfigFile: resolve(WEB_DIR, "eslint.literals.config.js"),
    cwd: WEB_DIR,
  });
  const [result] = await eslint.lintText(code, { filePath: resolve(WEB_DIR, file) });
  return (result?.messages ?? []).map((message) => message.ruleId ?? "parse-error");
}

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
