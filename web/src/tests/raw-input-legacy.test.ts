// @vitest-environment node
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { lintMessages } from "./lintFile";
import { RAW_INPUT_LEGACY } from "../../eslint.input-legacy.js";

const WEB_DIR = resolve(import.meta.dirname, "../..");

/** The texts of the messages that came up when `code` is linted as `file`. */
async function messages(file: string, code: string): Promise<string[]> {
  return (await lintMessages(file, code)).map((message) => message.message);
}

describe("text inputs come from shared/ui (style guide D1, D7)", () => {
  it("refuses a raw text input in a new file", async () => {
    const found = await messages("src/features/demo/View.tsx", "export const a = <input />;\n");
    expect(found.some((text) => text.includes("TextInput"))).toBe(true);
  });

  it("lets a checkbox, a radio button, a slider and a file picker be raw", async () => {
    for (const kind of ["checkbox", "radio", "range", "file"]) {
      const code = `export const a = <input type="${kind}" />;\n`;
      expect(await messages("src/features/demo/View.tsx", code)).toEqual([]);
    }
  });

  it("lets the TextInput of shared/ui draw it", async () => {
    expect(await messages("src/shared/ui/TextInput.tsx", "export const a = <input />;\n")).toEqual(
      [],
    );
  });

  it("keeps only files in the legacy list that still draw a raw input", () => {
    for (const file of RAW_INPUT_LEGACY) {
      expect(readFileSync(resolve(WEB_DIR, file), "utf8")).toMatch(/<input\b/);
    }
  });
});
