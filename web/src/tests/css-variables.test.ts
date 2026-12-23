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

const TOKENS_FILE = join(SRC, "shared", "theme", "tokens.css");
const BLOCK = /(:root|\[data-theme="[a-z]+"\])\s*\{([^}]*)\}/g;
const THEME_BLOCK = /^\[data-theme=/;

/** The names that the generated token file sets for every theme: in `:root` or in all theme blocks. */
function tokensOfEveryTheme(): Set<string> {
  const root = new Set<string>();
  const themes: Set<string>[] = [];
  for (const block of readFileSync(TOKENS_FILE, "utf8").matchAll(BLOCK)) {
    const names = new Set([...(block[2] ?? "").matchAll(DECLARED)].map((match) => match[1] ?? ""));
    if (THEME_BLOCK.test(block[1] ?? "")) themes.push(names);
    else names.forEach((name) => root.add(name));
  }
  const first = themes[0] ?? new Set<string>();
  [...first]
    .filter((name) => themes.every((theme) => theme.has(name)))
    .forEach((name) => root.add(name));
  return root;
}

/** Every name that some theme block of the token file sets. */
function tokensOfSomeTheme(): Set<string> {
  const names = new Set<string>();
  for (const block of readFileSync(TOKENS_FILE, "utf8").matchAll(BLOCK)) {
    [...(block[2] ?? "").matchAll(DECLARED)].forEach((match) => names.add(match[1] ?? ""));
  }
  return names;
}

describe("every CSS variable that a style reads exists", () => {
  it("has no token that only some of the themes set", () => {
    const everywhere = tokensOfEveryTheme();
    const partial = [...tokensOfSomeTheme()].filter((name) => !everywhere.has(name));
    expect(partial).toEqual([]);
  });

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
