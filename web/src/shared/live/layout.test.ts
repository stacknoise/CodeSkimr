import { readFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";

/** What a mark may set: paint, and the overlay that carries it. Never a size, a margin, a padding,
 * a border width, a font or the kind of box of the item itself (ADR 0275, rule 6). */
const PAINT = new Set([
  "content",
  "position",
  "inset",
  "pointer-events",
  "box-shadow",
  "animation",
  "background",
  "opacity",
]);

const here = path.dirname(new URL(import.meta.url).pathname);

/** The rules of a stylesheet as selector and declarations; enough for these small files. */
function rules(css: string): { selector: string; props: string[] }[] {
  const plain = css.replace(/\/\*[\s\S]*?\*\//g, "");
  const found: { selector: string; props: string[] }[] = [];
  for (const match of plain.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
    const selector = (match[1] ?? "").trim();
    const props = (match[2] ?? "")
      .split(";")
      .map((line) => line.split(":")[0]?.trim() ?? "")
      .filter((name) => name !== "" && !name.startsWith("--"));
    found.push({ selector, props });
  }
  return found;
}

describe("the marks of a scan change no layout", () => {
  const css = readFileSync(path.join(here, "live.module.css"), "utf8");

  it("only paint, and only the overlay may be positioned", () => {
    for (const rule of rules(css)) {
      for (const prop of rule.props) {
        expect(PAINT.has(prop), `${rule.selector} sets ${prop}`).toBe(true);
      }
      if (rule.props.includes("position")) {
        expect(rule.selector, "only a pseudo-element is positioned").toContain("::after");
      }
    }
  });

  it("dims a removed item by opacity only", () => {
    const props = rules(css)
      .filter((rule) => rule.selector === ".removed")
      .flatMap((rule) => rule.props);
    expect(props).toEqual(["opacity"]);
  });
});
