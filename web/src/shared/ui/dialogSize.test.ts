// The rule "dialogs have no fixed size" (docs/design.md, section 9, ADR 0169): the box of a dialog
// (a rule that is `position: fixed` and centred with `left: 50%`) takes the limits of
// `Dialog.module.css` (`composes: sized`), so its width stays between 360 and 960 px and its height
// follows the content up to 85 % of the window. A box with a reason of its own carries the marker
// `dialog-fixed:` in the rule.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { SRC, styleFiles } from "../../tests/sourceFiles";

const RULE = /(^|\n)([^\n{}]+)\{([^{}]*)\}/g;
const CENTRED = /position:\s*fixed[^}]*left:\s*50%|left:\s*50%[^}]*position:\s*fixed/;
const TAKES_LIMITS = /composes:\s*sized\s+from\s+"[^"]*Dialog\.module\.css"/;
const MARKER = "dialog-fixed:";
const SIZE_DECLARATION = /(?<![-\w])(?:height|max-height):\s*([^;]+);/g;
const MAX_HEIGHT_PERCENT = 85;

/** The dialog boxes of a style text that neither take the limits nor name a reason. */
export function unlimitedBoxes(css: string): string[] {
  const found: string[] = [];
  for (const match of css.matchAll(RULE)) {
    const body = match[3] ?? "";
    if (!CENTRED.test(body) || TAKES_LIMITS.test(body) || body.includes(MARKER)) continue;
    found.push((match[2] ?? "").trim());
  }
  return found;
}

/** The heights of a style text that are fixed or reach further than 85 % of the window. */
export function tallBoxes(css: string): string[] {
  const found: string[] = [];
  for (const match of css.matchAll(RULE)) {
    const body = match[3] ?? "";
    if (!CENTRED.test(body) || body.includes(MARKER)) continue;
    for (const size of body.matchAll(SIZE_DECLARATION)) {
      const value = size[1] ?? "";
      const percent = Number(/(\d+)vh/.exec(value)?.[1] ?? "0");
      if (percent > MAX_HEIGHT_PERCENT || !value.includes("vh")) found.push(value.trim());
    }
  }
  return found;
}

const relative = (file: string) => file.slice(SRC.length + 1).replaceAll("\\", "/");

describe("the size of dialogs", () => {
  it("finds a box without the limits and leaves a marked one alone", () => {
    const box = ".dialog { position: fixed; left: 50%; width: 500px; }";
    expect(unlimitedBoxes(box)).toEqual([".dialog"]);
    expect(
      unlimitedBoxes(
        '.dialog { composes: sized from "./Dialog.module.css"; position: fixed; left: 50%; }',
      ),
    ).toEqual([]);
    expect(
      unlimitedBoxes(".dialog { /* dialog-fixed: tabs */ position: fixed; left: 50%; }"),
    ).toEqual([]);
    expect(unlimitedBoxes(".bar { position: fixed; top: 0; }")).toEqual([]);
  });

  it("finds a fixed height", () => {
    expect(tallBoxes(".d { position: fixed; left: 50%; height: 700px; }")).toEqual(["700px"]);
    expect(tallBoxes(".d { position: fixed; left: 50%; max-height: 90vh; }")).toEqual(["90vh"]);
  });

  it("gives every dialog box the limits, file by file", () => {
    const missing = styleFiles().flatMap((file) =>
      unlimitedBoxes(readFileSync(file, "utf8")).map((rule) => `${relative(file)} ${rule}`),
    );
    expect(missing).toEqual([]);
  });

  it("keeps the height of a dialog from being fixed or above 85 % of the window", () => {
    const tall = styleFiles().flatMap((file) =>
      tallBoxes(readFileSync(file, "utf8")).map((size) => `${relative(file)} ${size}`),
    );
    expect(tall).toEqual([]);
  });
});
