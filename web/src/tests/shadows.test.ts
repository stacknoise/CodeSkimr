// @vitest-environment node
import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";

const SRC = resolve(import.meta.dirname, "..");
/** The generated file of the tokens holds the values themselves. */
const TOKENS_FILE = "tokens.css";
/** A colour with a value of its own: a colour function or a hex colour. */
const OWN_COLOUR = /\b(rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\(|#[0-9a-fA-F]{3,8}\b/;
/** A comment of a style file may name an issue such as #1201, which is no colour. */
const COMMENT = /\/\*[\s\S]*?\*\//g;
const SHADOW = /box-shadow:\s*([^;]+);/g;
/** A ring or an inset edge is a mark of a state, not a shadow of a popup. */
const MARK = /^(inset\b|0 0 0 )/;

/** The style files below `dir`. */
function styleFiles(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) {
      return styleFiles(path);
    }
    return entry.name.endsWith(".css") && entry.name !== TOKENS_FILE ? [path] : [];
  });
}

describe("shadows of popups come from design/tokens.toml (docs/design.md, section 8)", () => {
  it("has no shadow with a value of its own except a ring or an inset edge", () => {
    const own = styleFiles(SRC).flatMap((file) =>
      [...readFileSync(file, "utf8").matchAll(SHADOW)]
        .map((match) => (match[1] ?? "").trim())
        .filter((value) => !MARK.test(value) && !value.startsWith("var(--shadow-"))
        .map((value) => `${file}: ${value}`),
    );
    expect(own).toEqual([]);
  });

  it("has no colour of its own in a style file: the surfaces behind dialogs are tokens too", () => {
    const own = styleFiles(SRC).filter((file) =>
      OWN_COLOUR.test(readFileSync(file, "utf8").replace(COMMENT, "")),
    );
    expect(own).toEqual([]);
  });
});
