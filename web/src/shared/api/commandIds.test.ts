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
/** Commands of the registry that the web code does not call on purpose, each with its reason. A new
 * command either gets a call in the web code or a line here. */
const NOT_CALLED_BY_WEB: Record<string, string> = {
  "mcp_log.export": "the export of the MCP log is a command of the console",
  "scans.compare":
    "the screen of the changes asks `scans.impact`, which holds everything this one answers",
  // The four read commands of the editor extension are called by the shells in VS Code and Visual Studio.
  "editor.projects": "a read command for the editor shells (ADR 0261), not for the web",
  "editor.file_overview": "a read command for the editor shells (ADR 0261), not for the web",
  "editor.symbol_at": "a read command for the editor shells (ADR 0261), not for the web",
  "editor.file_findings": "a read command for the editor shells (ADR 0261), not for the web",
  // The tab of the reviews (ADR 0291, stage 1, package 1d) takes these out of the list.
  "review.create": "the screen of the reviews follows with package 1d of ADR 0291",
  "review.list": "the screen of the reviews follows with package 1d of ADR 0291",
  "review.get": "the screen of the reviews follows with package 1d of ADR 0291",
  "review.set_state": "the screen of the reviews follows with package 1d of ADR 0291",
  "review.delete": "the screen of the reviews follows with package 1d of ADR 0291",
  // The tab of the knowledge distribution (package 5b of ADR 0263) calls both.
  "git_history.knowledge": "the tab of the knowledge distribution follows with package 5b",
  "git_history.knowledge_read": "the tab of the knowledge distribution follows with package 5b",
  // The screens of the AI code review follow with the packages 2 to 4 of ADR 0257; each package
  // takes the commands it calls out of this list.
};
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

  it("has a call in the web code for every command of the registry, or a reason not to", () => {
    // Any string literal with the id counts: a few commands are named by a constant of their own
    // (`PREFERENCES_GET`) that the patterns above do not see.
    const called = new Set<string>();
    for (const file of sourceFiles(SOURCE_ROOT)) {
      for (const match of readFileSync(file, "utf8").matchAll(QUOTED)) {
        called.add(match[1] as string);
      }
    }
    const missing = [...ids].filter((id) => !called.has(id) && !(id in NOT_CALLED_BY_WEB));
    // A reason that has become false (the web code calls the command now) must go.
    const outdated = Object.keys(NOT_CALLED_BY_WEB).filter((id) => called.has(id) || !ids.has(id));
    expect(missing).toEqual([]);
    expect(outdated).toEqual([]);
  });
});
