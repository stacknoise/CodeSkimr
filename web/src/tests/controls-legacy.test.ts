// @vitest-environment node
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { ESLint } from "eslint";
import { describe, expect, it } from "vitest";
import { RAW_CONTROL_LEGACY_FILES } from "../../eslint.controls-legacy.js";

const WEB_DIR = resolve(import.meta.dirname, "../..");
const RAW_CONTROL = /<(button|select)\b/;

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

  it("keeps the list of old files short: a file without a raw control leaves it", () => {
    const done = RAW_CONTROL_LEGACY_FILES.filter(
      (file) => !RAW_CONTROL.test(readFileSync(resolve(WEB_DIR, file), "utf8")),
    );
    expect(done, "remove these files from eslint.controls-legacy.js").toEqual([]);
  });
});
