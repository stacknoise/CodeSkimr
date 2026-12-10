#!/usr/bin/env python3
"""Keep the composition root from growing back into a home of page logic (ADR 0213).

Two checks:

1. The lines of `crates/app/src` without tests must not be above `ceiling` in
   `tools/ci/app-size-ceiling.toml`. The number may only fall: a pull request that moves a page
   to `crates/screens` lowers it in the same pull request, and nobody raises it.
2. Every file in `crates/app/src/ui_commands/` must be named in `known_files` of that file. The
   list only shrinks; a new file there fails the check.

Lines without tests: all lines of a `.rs` file, minus the files that hold only tests (`tests.rs`,
`*_tests.rs`, `e2e.rs`) and minus everything from the first `#[cfg(test)]` line of a file on.

Exit code 0 = fine, 1 = violation, 2 = setup problem.
"""
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RULES = Path(__file__).with_name("app-size-ceiling.toml")
APP_SRC = Path("crates/app/src")
UI_COMMANDS = APP_SRC / "ui_commands"
TEST_ONLY_NAMES = {"tests.rs", "e2e.rs"}
TEST_ONLY_SUFFIX = "_tests.rs"
TEST_MARKER = "#[cfg(test)]"


def is_test_file(path):
    return path.name in TEST_ONLY_NAMES or path.name.endswith(TEST_ONLY_SUFFIX)


def lines_without_tests(path):
    count = 0
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.strip() == TEST_MARKER:
            break
        count += 1
    return count


def measure(root):
    total = 0
    for path in sorted((root / APP_SRC).rglob("*.rs")):
        if not is_test_file(path):
            total += lines_without_tests(path)
    return total


def unknown_files(root, known):
    found = {p.relative_to(root / UI_COMMANDS).as_posix() for p in (root / UI_COMMANDS).rglob("*.rs")}
    return sorted(found - set(known))


def check(root, rules):
    problems = []
    size = measure(root)
    if size > rules["ceiling"]:
        problems.append(
            f"crates/app/src has {size} lines without tests, above the ceiling {rules['ceiling']} "
            "(ADR 0213): move the logic of the page to crates/screens"
        )
    for name in unknown_files(root, rules["known_files"]):
        problems.append(f"new file crates/app/src/ui_commands/{name}: pages belong in crates/screens (ADR 0213)")
    return size, problems


def main():
    try:
        rules = tomllib.loads(RULES.read_text(encoding="utf-8"))
        size, problems = check(ROOT, rules)
    except (OSError, KeyError, tomllib.TOMLDecodeError) as err:
        print(f"setup problem: {err}", file=sys.stderr)
        return 2
    for problem in problems:
        print(f"violation: {problem}")
    if rules["ceiling"] - size > 0 and not problems:
        print(f"note: {size} lines, the ceiling {rules['ceiling']} can be lowered to {size}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
