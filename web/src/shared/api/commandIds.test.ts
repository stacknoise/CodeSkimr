import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

// ADR 0215: the TypeScript client is hand-written, so nothing generates its command ids. This test
// keeps it honest: every id the web code names must be a command of the registry. The registry
// itself is checked against `COMMAND_IDS` by the test `the_commands_are_offered`, so that list is
// the source of truth here.

const REGISTRY_TESTS = "../crates/app/src/ui_commands/tests.rs";
const SOURCE_ROOT = "src";
const LIST_START = "const COMMAND_IDS";
const LIST_END = "];";
const QUOTED = /"([a-z0-9_.]+)"/g;
/** A literal in a call of `runCommand`, with or without a type argument. */
const CALL = /runCommand(?:<[^(]*>)?\(\s*"([a-z0-9_.]+)"/g;
/** A constant whose name has COMMAND in it, or a block of them, as `COMMAND = { list: "x.y" }`. */
const CONSTANT = /\b(?!TIMED_)\w*COMMANDS?\w*\s*(?::[^=]+)?=\s*(\{[^}]*\}|"[a-z0-9_.]+")/g;
/** The tables of the timed commands name the id as the key of each entry. */
const KEYED = /\bTIMED_(?:COMMANDS|LEVELS)\b[^=]*=\s*(\{[^}]*\})/g;
const KEY = /"([a-z0-9_.]+)"\s*:/g;

/** The ids of the registry, read from the list the Rust test keeps equal to the registry. */
function registryIds(): Set<string> {
  const text = readFileSync(REGISTRY_TESTS, "utf8");
  const start = text.indexOf(LIST_START);
  const end = text.indexOf(LIST_END, start);
  const block = text.slice(text.indexOf("= [", start), end);
  return new Set([...block.matchAll(QUOTED)].map((match) => match[1] as string));
}

/** The source files of the web code without tests. */
function sourceFiles(folder: string): string[] {
  return readdirSync(folder).flatMap((name) => {
    const path = join(folder, name);
    if (statSync(path).isDirectory()) {
      return sourceFiles(path);
    }
    const isSource = /\.tsx?$/.test(name) && !/\.test\.tsx?$/.test(name);
    return isSource ? [path] : [];
  });
}

/** The ids that a source text names as commands. */
function namedIds(text: string): string[] {
  const calls = [...text.matchAll(CALL)].map((match) => match[1] as string);
  const constants = [...text.matchAll(CONSTANT)].flatMap((match) =>
    [...(match[1] as string).matchAll(QUOTED)].map((quoted) => quoted[1] as string),
  );
  const keyed = [...text.matchAll(KEYED)].flatMap((match) =>
    [...(match[1] as string).matchAll(KEY)].map((key) => key[1] as string),
  );
  return [...calls, ...constants, ...keyed];
}

describe("the command ids of the web code", () => {
  const ids = registryIds();

  it("reads the registry list", () => {
    expect(ids.size).toBeGreaterThan(100);
  });

  it("names only commands that the registry has", () => {
    const unknown: string[] = [];
    let named = 0;
    for (const file of sourceFiles(SOURCE_ROOT)) {
      for (const id of namedIds(readFileSync(file, "utf8"))) {
        named += 1;
        if (!ids.has(id)) {
          unknown.push(`${file}: ${id}`);
        }
      }
    }
    expect(named).toBeGreaterThan(50);
    expect(unknown).toEqual([]);
  });
});
