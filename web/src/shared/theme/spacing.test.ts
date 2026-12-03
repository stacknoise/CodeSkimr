// The rule "spaces lie on the scale of the design tokens" (docs/design.md, section 10, ADR 0169):
// gap, padding and margin use `var(--space-n)` or a step of the scale (4, 6, 8, 10, 12, 16, 24 and
// 32 px) and 0. Older style files are named in `SPACING_LEGACY`; that list may only shrink.
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { SRC } from "../../tests/sourceFiles";
import { SPACING_LEGACY } from "./spacing.legacy";

/** The steps of `spacing` in `design/tokens.toml`, in pixels. */
const SCALE = [4, 6, 8, 10, 12, 16, 24, 32];
const SPACE_DECLARATION =
  /(?<![\w-])(gap|row-gap|column-gap|padding(?:-[a-z]+)*|margin(?:-[a-z]+)*)\s*:\s*([^;{}]+);/g;
const VARIABLE = /var\([^)]*\)/g;
const PIXELS = /(-?\d+(?:\.\d+)?)px/g;

/** The declarations of a style text whose pixel value is neither 0 nor a step of the scale. */
export function offScale(css: string): string[] {
  const found = new Set<string>();
  for (const match of css.matchAll(SPACE_DECLARATION)) {
    const value = (match[2] ?? "").replace(VARIABLE, "");
    for (const pixels of value.matchAll(PIXELS)) {
      const size = Math.abs(Number(pixels[1]));
      if (size !== 0 && !SCALE.includes(size)) found.add(`${match[1]}: ${pixels[1]}px`);
    }
  }
  return [...found].sort();
}

function styleFiles(folder: string): string[] {
  return readdirSync(folder).flatMap((name) => {
    const path = join(folder, name);
    if (statSync(path).isDirectory()) return styleFiles(path);
    return path.endsWith(".css") ? [path] : [];
  });
}

const relative = (file: string) => file.slice(SRC.length + 1).replaceAll("\\", "/");

describe("spacing on the scale of the design tokens", () => {
  it("finds a space off the scale and leaves the steps, 0 and variables alone", () => {
    expect(offScale(".a { padding: 14px 8px; margin: 0 var(--space-6); gap: 3px; }")).toEqual([
      "gap: 3px",
      "padding: 14px",
    ]);
  });

  it("allows no new space off the scale, file by file", () => {
    const fresh = styleFiles(SRC)
      .map((file) => [relative(file), offScale(readFileSync(file, "utf8"))] as const)
      .filter(([file, found]) => {
        const known = SPACING_LEGACY[file] ?? [];
        return found.some((entry) => !known.includes(entry));
      })
      .map(([file]) => file);
    expect(fresh).toEqual([]);
  });

  it("keeps the list of known deviations honest: what is clean leaves it", () => {
    const stale = Object.entries(SPACING_LEGACY)
      .filter(([file, known]) => {
        const found = offScale(readFileSync(join(SRC, file), "utf8"));
        return known.some((entry) => !found.includes(entry));
      })
      .map(([file]) => file);
    expect(stale).toEqual([]);
  });
});
