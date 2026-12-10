# 0184 – Bars per language and per rule: how much each result stands on, the third step of "from guesses to sure results"

Status: accepted (the product owner chose this step on 2026-12-04 from a decision card: "Only bars per language and rule"; Mock 73 A). Label `blueprint-change`: it adds a command (`rules.coverage`), a table of the project database (`statistics_languages`, schema version 40) and elements to the screens Rules and Layers (blueprint B.6 family).

## Context

ADR 0181 added the card "How sure is this result?": one number for the whole scan. A scan of two languages hides the difference: C# with a level 2 index is 100 % certain, TypeScript without one is 0 % certain, and the card says 75 %. Likewise a rule "0 violations" says nothing about how many references it could judge at all. Mock 73 A shows a bar per language below the sentence and a bar per rule.

## Decision

1. **A bar per language on the card.** The sums of the certain and the presumed references are kept per language of the symbol the reference points to, next to the other counted numbers of a snapshot (`statistics_languages`, counted in the same pass as `statistics_facets`), and `stats.overview` answers them as `languages`. The card shows one row per language that has references: name, bar, "N % certain". A snapshot counted before this version has no rows and shows no bars per language until it is counted again (a new scan, or a change of the test folders); the card never invents numbers.
2. **A bar per rule.** The new command `rules.coverage` (read-only) answers for each rule, in the order of `rules.show`, how many references it is about and how many of them are certain. A rule is about the references that start where it looks: `forbid` the references from its `from` module, `public_api` the references from outside its module, the layers the references that start in a layer, the cycle rule all references. The certain ones it judges (`checked`); the presumed ones it leaves out (`uncertain`, counted once per place, not per candidate). The command uses the same second pass as `report_covered` (ADR 0140), which walks the uncertain references too, so the screen asks for it **after** `rules.show` and a failure only leaves the bars out.
3. **Wording.** Each rule shows the thin bar and "N judged, M presumed" or "all N judged"; the tooltip says that "0 violations" holds for the certain references only. Texts in `locales/*/certainty.ftl` and `rules.ftl`.
4. **No new claim without data.** A rule that is about no reference shows no bar.

## Not decided here

- Starting level 2 from the card ("Start level 2 for TypeScript ...") is a later step; level 2 as the standard way is still open (ADR 0171).
- The same bars for the dependency check and the impact analysis.
- The per-language numbers count the language of the referenced symbol; references across a bridge are counted for the language they point to.

## Consequences

- `crates/application/src/rules/evaluate.rs`: `Rule::concerns`, `RuleCoverage`, `Evaluated::by_rule`, `RulesReport::by_rule`.
- `crates/app/src/ui_commands/rules_coverage.rs` (new command, registered and listed in the command tests), `stats.rs` (`languages` in the overview).
- `crates/adapters/storage`: migration 0040 (`statistics_languages`), written and deleted with the other statistics rows, read in `summary`.
- `web/src/shared/certainty/ShareBar`, `JudgedOn` (languages), `web/src/features/rules/coverage.ts` and `RuleCard`.
- `docs/ui.md` and `docs/storage.md` describe the bars and the table.
