# 0185 – The language packs say which languages the pattern rules judge

Status: accepted by the product owner on 2026-12-04 (#1132, follow-up of ADR 0152). Label `blueprint-change`: it adds an optional table to `language.toml` (`docs/language-packs.md`) and one line to the list of its contents in blueprint 8.1.

## Context

The detection of design patterns (ADR 0152) judges only languages whose packs deliver inheritance, implementation and type-use edges. The core held that list as a constant, `PATTERN_LANGUAGES` in `crates/application/src/consts.rs`. Language knowledge belongs in `languages/<lang>/` (blueprint 3): a new pack that delivers these facts had to be added in the core as well, and a pack that stopped delivering them stayed on the list.

## Decision

1. **A pack declares it.** `language.toml` gets an optional table `[patterns]` with `judged` (default `false`). A pack sets `judged = true` when it delivers the facts of the pattern rules. The seven packs that were on the list (Rust, TypeScript, TSX, Java, C#, Kotlin, Python) set it; no other pack does, so nothing changes for users.
2. **The core asks through a port.** `codeskimr_application::ports::PatternLanguages` has one method, `judged()`, the set of language ids. `patterns_of` and `find_in_project` take it instead of the constant; the constant is gone.
3. **The adapter reads the manifests.** `codeskimr_parsing::PackPatternLanguages` reads `[patterns]` of every `language.toml` below the packs folder once (manifests only, no grammar or query is compiled) and keeps the set. A folder that cannot be read gives the empty set and is tried again at the next call; the answer then names every language as not judged instead of failing.
4. **Wiring.** The UI command `patterns.find` and the MCP tool `find_patterns` get the adapter from the packs folder of the installation, next to the other pack readers. Tests use `FixedPatternLanguages`.

## Consequences

- Adding a language to the pattern detection is a change in its pack only (plus the golden tests of the rules).
- `not_judged` in the answer is derived from the same set, so the page, `codeskimr patterns` and the MCP tool keep agreeing.
- A test (`crates/adapters/parsing/tests/packs.rs`) pins the seven languages, so a pack that loses or gains the table changes a test on purpose.
- No new dependency, no change to the stored data, no new setting. `docs/language-packs.md` describes the table.
