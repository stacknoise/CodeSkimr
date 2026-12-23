# 0249 – Literals for Rust, cognitive complexity, parameters and literals for Kotlin

Status: accepted (the product owner asked for the fix on 2026-12-16, issues #1845 and #1846, found in the demo project "Nordhafen Lager"). Label `blueprint-change`: it changes what `CHK-101`, `CHK-105` and `CHK-106` report and amends ADR 0058, which left Rust to the Dylint lint.

## Context

The demo project showed two gaps. For Kotlin, `check` listed `CHK-105` and `CHK-106` under `not_checked`, and a function with six parameters and deep nesting was not reported. For Rust, `CHK-101` reported nothing, although literals stand in the code. `not_checked` names only rule codes, never the language that causes the gap, so in a project with several languages a reader could not tell that Rust and Kotlin were the ones not measured.

ADR 0058 kept Rust out of the pack rollout because `#[cfg(test)]` modules inside `src` were not recognised and would give false findings.

## Decision

1. **Kotlin** gets cognitive complexity (`if`, `else`, `when`, loops, `catch`, runs of `&&` and `||`, `break` and `continue` with a label, nesting through lambdas), the parameter count (`function_value_parameters`, with defaults and `vararg`) and literals (numbers, strings, characters; exceptions: 0 and 1 with their suffixes, the empty string, values in annotations). A local `val` is no exception, because Kotlin has `const val` and a named constant for it.
2. **Rust** gets literals in its pack. Exceptions: 0 and 1 with a suffix, the empty string, a format string without a letter outside its placeholders (`"{a}{b}"`), the index of a tuple field, the value of a `const` or `static` item in a function, the arguments of `cfg!`, `env!` and `option_env!`, and what an attribute holds. A format string with fixed text counts, as it does for the Dylint lint.
3. **Test code inside a file.** The check reports no literals (`CHK-101`) for functions that a pack marks as test code (`#[cfg(test)]`, `#[test]`, ADR 0141), in all languages. Before, only whole test files were skipped, so a Rust `mod tests` would be measured like production code. The other rules and the duplicate comparison still see these functions, as before.
4. **Build scripts** (`build.rs`) are exempt from `CHK-101` like `tools/` (blueprint R-06 already allows them for the Dylint lint).
5. **Display.** The rule stays in `not_checked` while a pack does not count it. The languages behind a rule in `not_checked` are named by `not_checked_languages` (issue #1852); the packs ABAP, Dart, R, Ruby and Swift (all three rules) and PHP (literals) still lack the counts.
6. **Own repository.** The two `#[cfg(test)]` modules that `main.rs` declares in other files (`e2e.rs`, `oauth_stub.rs`) are named in `conventions.test_patterns` of `.codeskimr.toml`, because the attribute stands in another file.

## Consequences

- Rust projects get `CHK-101` findings from the check, the MCP tool and the UI, not only from the Dylint lint. The Dylint lint stays the rule in CI for this repository.
- The first check of a Kotlin or Rust project after the update can report new findings. A project that does not want them uses the baseline or `conventions.disabled_rules`.
- Test functions inside `src` of other languages (Java and Kotlin with test annotations, Python) no longer give `CHK-101` findings.
- Known gaps: macros other than the format family are read as plain token trees; a literal in a macro definition (`macro_rules!`) is not counted for anyone.
