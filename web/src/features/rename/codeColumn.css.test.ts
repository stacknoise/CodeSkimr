import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { SRC } from "../../tests/sourceFiles";

const CSS = readFileSync(join(SRC, "features/rename/RenameDialog.module.css"), "utf8");

/** The text of the last rule of the style file that starts with this selector on its own line. */
function rule(selector: string): string {
  const pattern = new RegExp(`^${selector.replace(".", "\\.")} \\{([^}]*)\\}`, "gm");
  return [...CSS.matchAll(pattern)].map((match) => match[1] ?? "").join("\n");
}

describe("the code column of the lists of the rename dialog", () => {
  it("breaks a long line instead of cutting it with an ellipsis", () => {
    const code = rule(".code");
    expect(code).toContain("white-space: pre-wrap");
    expect(code).toContain("overflow-wrap: anywhere");
    expect(code).not.toContain("text-overflow");
    expect(code).not.toContain("overflow: hidden");
  });

  it("lets the cell of the column grow with its content", () => {
    const cell = rule(".codeCell");
    expect(cell).not.toContain("max-width");
    expect(cell).not.toContain("overflow");
  });
});
