# 0141 – Test code inside source files

Status: proposed (issue #976, decision of Anton open)

## Context

Today a symbol counts as test code only if its **file** matches `test_patterns` of the pack. Rust keeps most unit tests in the file they test: `#[cfg(test)] mod tests { … }`, single `#[test] fn …`, also `#[cfg(all(test, target_os = "linux"))]`. Their symbols count as production code. The effects, seen when CodeSkimr scans itself:

- `find_unused` without `include_tests` lists helpers that only a test uses (for example `locked_pages` in `codeskimr_secrets::memory`).
- Usages from such tests count as production usages, so a symbol looks used while only its test uses it; impact and layer figures include them.
- The ranking `test` and the statistics by source (ADR 0097) miss this code.

## Options

1. Keep the file rule only. Cheap, but the effects above stay.
2. Mark the **symbol** as test code from the attributes written above it, driven by the language pack, and store the mark. Everything inside a marked symbol is marked too.
3. Derive the mark at query time from the source text. Rejected: the queries read the database only (blueprint 4), and a re-parse per query is far too slow.

## Decision

Option 2, first for the Rust pack. Other packs follow with their own markers (`@Test` in Java and Kotlin, `[Fact]` in C#, `test_` functions in Python) in separate work packages; a pack without the table behaves as today.

**The rule in `language.toml`.** A new table `test_code`:

```toml
[test_code]
attribute_kinds = ["attribute_item"]      # sibling nodes directly above a declaration
markers = ['^#\[(\w+::)*test\b', '^#\[cfg\((.*\W)?test\b']
except = ['\bnot\(\s*test\b']              # cfg(not(test)) is production code
```

A declaration is test code if one of the attribute nodes directly above it matches a marker and no `except` pattern. A symbol inside a test declaration is test code (so `mod tests` marks every function in it). The match runs on the text of the attribute, no code is evaluated. Inner attributes at the top of a file (`#![cfg(test)]`) are not read; such a file is a test file by `test_patterns` anyway.

**Domain.** `Symbol` stays as it is. The marks are a set of symbol ids per snapshot (`TestSymbols`), written next to the symbols by the pipeline (the analyzer returns them, as it returns the crate roots of ADR 0136).

**Storage.** New table `test_symbols(snapshot_id, symbol_id)`, one row per marked symbol, deleted with the snapshot, listed in the table sizes (docs/storage.md, `projects.ftl`). Only marked symbols have a row, so a project without Rust tests pays nothing.

**Where the mark counts.**
- The resolver gives a reference the kind `test` if its file is a test file (as today) **or** its source symbol is marked.
- The judgement of unused symbols (`fact.test`) is true if the file is a test file or the symbol is marked, so `include_tests = false` hides marked symbols, and `tests_hidden` counts them.
- The statistics by source (ADR 0097) count marked symbols as test code.
- The tool `get_symbol` and the UI show a symbol as test code in `test` (new field, `true` only when marked, so existing consumers see no change).

## Consequences

- Without `include_tests`, `find_unused` stops listing code that only tests use, and usage counts of production symbols fall by the calls made from in-file tests. This is a **visible change of numbers** on every Rust project: a scan with the new version differs from one before it, with the same code.
- A snapshot made before the change has no table rows: all symbols stay unmarked until the next scan of the file (incremental) or a full scan. No migration of old data is needed.
- The new table makes the file larger by one row per test function; for CodeSkimr itself this is some thousand rows.
- Recall stays the goal (ranking): the markers are literal patterns; a test that is hidden behind a macro or a custom attribute (`#[rstest]`, `#[tokio::test]` is covered by `(\w+::)*test`) is not marked and stays visible. Packs can add patterns.

## Open questions for the product owner

1. **Scope:** Rust only now, other languages in later packages (recommended), or all packs in this package?
2. **Visibility of the change:** the numbers move; a line in the changelog and the manual is planned. Anything more?
