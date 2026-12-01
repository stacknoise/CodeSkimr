# 0142 – A baseline of known convention findings

Status: accepted (product owner, 2026-11-30, decision card of issue #1018: "Baseline file in the project"). Labelled `blueprint-change`: it adds a project file and a way to write it. Follow-up of ADR 0058, ADR 0070, ADR 0134 and ADR 0135.

## Context

Run on CodeSkimr's own code (#970), `check_conventions` reports hundreds of findings on a green `main`. They are known debts, and a person or an agent that runs the check before every commit drowns in them: the new finding of the change at hand is one among 439. The check can narrow the files (`paths`), but a changed file still lists its old findings.

## Decision

1. **The file.** (The name is `.codeskimr-conventions-baseline.toml`: `.codeskimr-baseline.toml` already holds the held state of the architecture rules, ADR 0104; the two files are independent and neither reads or writes the other.) A project may have `.codeskimr-conventions-baseline.toml` in its folder, next to `.codeskimr.toml`. It holds one table per known finding:

   ```toml
   [[known]]
   rule = "CHK-104"
   path = "crates/app/src/check.rs"
   symbol = "check::run"
   ```

   A finding is *known* if the file has an entry with the same rule, path and symbol. Lines are not part of the key, so moving code does not turn a known finding into a new one. The file is plain text that belongs into the repository and is reviewed like code.
2. **The check applies it.** `ConventionChecker::check` removes the known findings from `findings` and hands them back in `known`; the report says how many were hidden. It does so for every user of the check (console, MCP, UI), because the use case does it. A missing file is no baseline. A file that is not valid gives `CFG-102`; a check never guesses what a broken baseline meant.
3. **It does not hide more than it names.** An entry hides the findings of one rule at one symbol and nothing else. A symbol that gets a second, different rule violation shows it as new. A known finding that gets worse (a longer function) stays known: the baseline records the debt, not its size. A finding without an entry is new.
4. **Writing it.** `codeskimr check --update-baseline` runs the check over the whole project and writes every finding it finds (known and new) as the new baseline, sorted by path, symbol and rule; the entries of fixed findings drop out. It refuses to run with `paths`, because a partial run would delete the entries of the files it did not look at. A baseline that cannot be written gives `CFG-108`. `--include-known` lists the known findings after the new ones, marked as known.
5. **MCP.** `check_conventions` applies the baseline and answers `known` (their number). With `include_known: true` the known findings are listed too, each with `"known": true`. There is no MCP tool that writes the baseline: a write tool needs its own permission and ADR (ADR 0134).
6. **The UI** shows the same: the screen Conventions says how many findings are known and offers a switch to show them. Writing the baseline from the screen is the strip on the tab "Check" (mock 65 variant A, chosen by the product owner on 2026-12-01) with the command `conventions.baseline`, which does what `--update-baseline` does.
7. **Not done.** A baseline entry has no reason and no expiry; the debt is in the file, and the team decides in review to shrink it. `CHK-103` (layer violations) and the architecture rules (ADR 0104) are not part of it: they have their own switches and exceptions.

## Consequences

- The report has `known` findings; the checker reads one more file through the port `SourceText`. No new port, no database change.
- New error code `CFG-108` (baseline not writable). Documented in `docs/conventions.md`, `docs/cli.md`, `docs/mcp.md` and the manual.
- Dogfooding: CodeSkimr commits its own baseline; the check before a commit then reports only what the change adds.
