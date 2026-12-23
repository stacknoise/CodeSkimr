// @vitest-environment node
import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";

const SRC = resolve(import.meta.dirname, "..");
const STYLE_EXTENSION = ".css";
const SOURCE_EXTENSIONS = [".css", ".ts", ".tsx"];
/** A custom property that a style file reads, with or without a fallback value. */
const USED = /var\(\s*(--[a-z0-9-]+)\s*([,)])/gi;
/** A custom property that is declared, in a style file or by a script. */
const DECLARED = /(--[a-z0-9-]+)\s*:/gi;
const SET_BY_SCRIPT = /["'`](--[a-z0-9-]+)["'`]/gi;

/** The files below `dir` with one of the extensions. */
function filesBelow(dir: string, extensions: string[]): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) {
      return filesBelow(path, extensions);
    }
    return extensions.some((ext) => entry.name.endsWith(ext)) ? [path] : [];
  });
}

/** Every name that something declares or sets: the tokens, local properties and those of scripts. */
function declaredNames(): Set<string> {
  const names = new Set<string>();
  for (const file of filesBelow(SRC, SOURCE_EXTENSIONS)) {
    const text = readFileSync(file, "utf8");
    for (const match of text.matchAll(DECLARED)) names.add(match[1] ?? "");
    for (const match of text.matchAll(SET_BY_SCRIPT)) names.add(match[1] ?? "");
  }
  return names;
}

describe("every CSS variable that a style reads exists", () => {
  it("has no var(--name) without a value and without a fallback (issue 2169: --soft painted black)", () => {
    const declared = declaredNames();
    const unknown = filesBelow(SRC, [STYLE_EXTENSION]).flatMap((file) =>
      [...readFileSync(file, "utf8").matchAll(USED)]
        .filter((match) => match[2] === ")" && !declared.has(match[1] ?? ""))
        .map((match) => `${file}: ${match[1]}`),
    );
    expect(unknown).toEqual([]);
  });
});
