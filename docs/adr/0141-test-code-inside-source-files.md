# 0141 – Test code inside source files

Status: accepted (decision of Anton of 2026-11-30, card answered with "Ja, alle Sprachpakete gleich")

## Context

Until now a symbol counted as test code in two ways only: its **file** matches `test_patterns` of the pack, or it lies inside a module or namespace named like a test folder (`mod tests`, ADR 0097, `mark_tests`). Rust, and other languages, keep tests next to the code they test in other forms: `#[test] fn …` outside a `tests` module, helpers behind `#[cfg(test)]` or `#[cfg(all(test, target_os = "linux"))]`, JUnit methods in the production class. These symbols counted as production code. Seen when CodeSkimr scans itself:

- `find_unused` without `include_tests` lists helpers that only a test uses, and the tests themselves (`locked_pages` in `codeskimr_secrets::memory`).
- The uses made by such code are no `test` references. The resolver decides the kind by file only, so these uses count as production usages in the counts, the layer graph and the impact of a change.

## Options

1. Keep the file rule and the module name rule only.
2. Mark the **symbol** as test code from what is written at it, driven by the language pack, and store the mark with the symbol. Everything inside a marked symbol is marked too.
3. Derive the mark at query time from the source text. Rejected: the queries read the database only, and a parse per query is far too slow.

## Decision

Option 2, for all packs through one mechanism, which every pack can use. A pack names what marks a test in its own table `[test_code]` of `language.toml`; a pack without the table has no such convention.

**The rule.** `decoration_kinds` are the node kinds of attributes or annotations. The decorations of a declaration are the siblings of that kind directly above it (comments in between do not break the run) and its children and grandchildren of that kind, outside its body. A declaration is a test if one of the whole words of `words` stands in its decorations and none of `except_words`; text in double quotes is not read (`#[cfg(feature = "test")]` is no test). `callable_prefixes` and `type_prefixes` mark functions, methods and classes by the start of their name, `type_suffixes` classes by the end of their name (compared as written: `Test` matches `OrderTest`, not `Contest`). `ignore_case` compares without regard to case. Nothing is evaluated, the text is compared. A symbol inside a marked symbol is marked, so `#[cfg(test)] mod tests` marks every function in it.

**Packs.**

| Pack | What marks a test |
| --- | --- |
| Rust | an attribute with the word `test`, `test_case`, `rstest` or `bench` (`#[test]`, `#[tokio::test]`, `#[cfg(test)]`, `#[cfg(all(test, unix))]`), except `not` and `cfg_attr` (`#[cfg(not(test))]`, `#[cfg_attr(test, derive(Debug))]`) |
| Java, Kotlin | the annotations `Test`, `ParameterizedTest`, `RepeatedTest`, `TestFactory`, `TestTemplate` |
| C# | the attributes `Fact`, `Theory`, `Test`, `TestCase`, `TestCaseSource`, `TestMethod`, `DataTestMethod`, `TestFixture`, `TestClass` |
| Python | classes with the base `TestCase`, `IsolatedAsyncioTestCase` or `AsyncTestCase` (`class Checks(unittest.TestCase)`), and everything inside; names such as `test_…` do not mark, because production code has them too (#1028) |
| Go, JavaScript, TypeScript, TSX | none: their tests sit in files that `test_patterns` know (`*_test.go`, `*.test.ts`) or in calls such as `it(...)` that are no symbols |
| C++ | the functions that the grammar reads for the macros `TEST`, `TEST_F`, `TEST_P`, `TYPED_TEST` (GoogleTest, by the prefix `TEST`), `BOOST_AUTO_TEST_CASE` and `BOOST_FIXTURE_TEST_CASE` |
| PHP | an attribute with the word `Test` (`#[Test]`), and classes with the base `TestCase` (`extends TestCase`) or whose name ends in `Test` or `TestCase`; the methods inside such a class are marked with it |
| Ruby | classes with the base `Test` or `TestCase` (`class Checks < Minitest::Test`, `< ActiveSupport::TestCase`) or whose name ends in `Test` or `TestCase`; the methods inside are marked with it; names such as `test_…` do not mark (#1028) |
| ABAP | a class whose definition holds the words `FOR TESTING` (compared without regard to case: the grammar has no node for the clause, so the identifiers of the definition are read); the methods of its implementation belong to the class and are marked with it |
| C | none: `TEST(...) { }` is read as a call and a block, not as a function, so there is no symbol to mark; a test file is a test file by `test_patterns` |

**Domain.** `Symbol` has a flag `is_test`, `true` only for a symbol marked this way.

**Storage.** Migration 34: the column `symbol_rows.is_test` (default 0) and the view `symbols` shows it. The row follows its file like every symbol row (ADR 0032), so an incremental scan keeps the marks of the files it does not analyse again, and a project without marked symbols pays one byte per row.

**Where the mark counts.**
- The resolver gives a use the kind `test` if its file is a test file (as before) **or** its source symbol is marked. A marked symbol is no target of a use from code that is no test (as a symbol of a test file is not, issue #469).
- `symbol_statistics.test` (and with it `find_unused`, the ranking and the statistics) is true if the file is a test file, a name rule of ADR 0097 applies **or** the symbol is marked. A file that holds a use of kind `test` is no longer taken for a test file if the source of that use is marked: it may be test code inside a production file.

**Old data.** The text of the naming rules changes (revision 6 and the text of every `[test_code]`), so the first scan after the update is a full scan. A snapshot written before has no marks.

## Consequences

- Without `include_tests`, `find_unused` stops listing test functions and test helpers of in-file tests, and lists the production helpers that only tests use. This is a **visible change of numbers** on every project with such tests: the same code gives other numbers than before the update. The manual and the changelog say so.
- Usage counts of production symbols fall by the calls made from in-file tests, as they already did for `mod tests`.
- A test that a pack cannot see (a custom attribute, a macro that generates tests) stays production code. Recall comes first (ranking in blueprint 9.4): a missed test costs a false "unused" at most, a wrong mark would hide real code, so the words are exact and the exceptions (`not`, `cfg_attr`) are listed.
- Python marks classes by their `TestCase` base, not by name: pytest functions `test_…` outside such a class are not marked (they usually sit in test files anyway), and a production function called `test_connection` stays production (#1028).
- `ignore_arguments = true` (Java, Kotlin, C#) reads the words of a decoration only outside parentheses, so `@Import(Test.class)` or `[Authorize(Roles = Test)]` mark nothing (#1029).
- Level 2 symbols (origin `index`) are never marked.
- Not covered: an `impl` block with `#[cfg(test)]` (the block is no symbol, its methods carry no attribute of their own), and inner attributes at the top of a file (`#![cfg(test)]`; such a file is a test file by its name).
- Addendum (2026-11-30, issue #1027): the table `[test_code]` has a new key `type_suffixes`. Not covered: PHP `@test` in a docblock and Catch2 `TEST_CASE("...")` (no symbol), because a comment or a string argument is no decoration. A production function whose name starts with `TEST` (C++) is marked; the macro names are exact and in capitals, so the loss is a false "unused" at most.
