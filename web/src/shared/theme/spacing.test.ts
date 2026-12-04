// The rule "spaces lie on the scale of the design tokens" (docs/design.md, section 10, ADR 0169):
// gap, padding and margin use `var(--space-n)` or a step of the scale (4, 6, 8, 10, 12, 16, 24 and
// 32 px) and 0; rem, em and percent are no steps, and neither is a space in an inline `style` of a
// component. Older files are named in `SPACING_LEGACY`, with one entry for every deviation (so a
// second one of the same kind is noticed); that list may only shrink.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { componentFiles, SRC, styleFiles } from "../../tests/sourceFiles";
import { SPACING_LEGACY } from "./spacing.legacy";

/** The steps of `spacing` in `design/tokens.toml`, in pixels. */
const SCALE = [4, 6, 8, 10, 12, 16, 24, 32];
const SPACE_DECLARATION =
  /(?<![\w-])(gap|row-gap|column-gap|padding(?:-[a-z]+)*|margin(?:-[a-z]+)*)\s*:\s*([^;{}]+);/g;
const VARIABLE = /var\([^)]*\)/g;
const LENGTHS = /(-?\d+(?:\.\d+)?)(px|rem|em|%)(?![a-z])/g;
const INLINE_STYLE = /style=\{\{([\s\S]*?)\}\}/g;
const INLINE_SPACE =
  /["']?(gap|rowGap|columnGap|row-gap|column-gap|padding[A-Za-z-]*|margin[A-Za-z-]*)["']?\s*:/g;

/** The declarations of a style text whose length is neither 0 nor a step of the scale, one entry for
 * each occurrence, sorted. Pixels count only off the scale; rem, em and percent always. */
export function offScale(css: string): string[] {
  const found: string[] = [];
  for (const match of css.matchAll(SPACE_DECLARATION)) {
    const value = (match[2] ?? "").replace(VARIABLE, "");
    for (const length of value.matchAll(LENGTHS)) {
      const size = Math.abs(Number(length[1]));
      const onScale = length[2] === "px" && (size === 0 || SCALE.includes(size));
      if (size !== 0 && !onScale) found.push(`${match[1]}: ${length[1]}${length[2]}`);
    }
  }
  return found.sort();
}

/** The spaces a component sets in an inline `style` (they belong in a style file), one entry for
 * each, sorted. */
export function inlineSpaces(component: string): string[] {
  const found: string[] = [];
  for (const block of component.matchAll(INLINE_STYLE)) {
    for (const key of (block[1] ?? "").matchAll(INLINE_SPACE)) {
      found.push(`inline ${key[1]}`);
    }
  }
  return found.sort();
}

/** The path of a file below `src`. */
const relative = (file: string) => file.slice(SRC.length + 1).replaceAll("\\", "/");

/** The entries of every checked file, by its path below `src`: style files and components. */
export function deviations(): Record<string, string[]> {
  const read = (file: string) => readFileSync(file, "utf8");
  const entries = [
    ...styleFiles().map((file) => [relative(file), offScale(read(file))] as const),
    ...componentFiles().map((file) => [relative(file), inlineSpaces(read(file))] as const),
  ];
  return Object.fromEntries(entries.filter(([, found]) => found.length > 0));
}

/** How often `entry` occurs in `list`. */
const times = (list: readonly string[], entry: string) =>
  list.filter((one) => one === entry).length;

describe("spacing on the scale of the design tokens", () => {
  it("finds a space off the scale and leaves the steps, 0 and variables alone", () => {
    expect(offScale(".a { padding: 14px 8px; margin: 0 var(--space-6); gap: 3px; }")).toEqual([
      "gap: 3px",
      "padding: 14px",
    ]);
  });

  it("counts every occurrence and finds rem, em and percent", () => {
    expect(
      offScale(".a { padding: 1px; } .b { padding: 1px 1px; margin: 2rem; gap: 5%; }"),
    ).toEqual(["gap: 5%", "margin: 2rem", "padding: 1px", "padding: 1px", "padding: 1px"]);
  });

  it("finds the spaces of an inline style and no other property", () => {
    const source = "<div style={{ width: `${a}px`, paddingLeft: 4, 'margin-top': b }} />";
    expect(inlineSpaces(source)).toEqual(["inline margin-top", "inline paddingLeft"]);
  });

  it("allows no new space off the scale, file by file and occurrence by occurrence", () => {
    const fresh = Object.entries(deviations())
      .filter(([file, found]) => {
        const known = SPACING_LEGACY[file] ?? [];
        return found.some((entry) => times(found, entry) > times(known, entry));
      })
      .map(([file]) => file);
    expect(fresh).toEqual([]);
  });

  it("keeps the list of known deviations honest: what is clean leaves it", () => {
    const now = deviations();
    const stale = Object.entries(SPACING_LEGACY)
      .filter(([file, known]) => {
        const found = now[file] ?? [];
        return known.some((entry) => times(known, entry) > times(found, entry));
      })
      .map(([file]) => file);
    expect(stale).toEqual([]);
  });
});
