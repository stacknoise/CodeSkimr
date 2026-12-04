# 0183 – A time budget for the convention check of a whole project

Status: accepted (decision of Anton of 2026-12-04: "3000 ms je 100.000 Zeilen"). Labelled `blueprint-change` (a new budget in blueprint 16.1). Follow-up of #969, PR #1310, issue #1311.

## Context

`check_conventions` (MCP), `codeskimr check` (console) and the screen "Conventions" read every file of a project, measure functions, find duplicates and compare the findings with the baseline. PR #1310 made the whole-project check much faster, but nothing keeps it so: a change that makes it slow again would only show when someone runs it on a large project. All other interactions that read a whole project have a budget in blueprint 16.1.

Measured on this repository (about 300,000 lines of Rust and TypeScript, release build, Linux, 4 cores): the console check takes 6.0 to 6.3 s in three runs, so about 2 s for 100,000 lines. The MCP tool measured about 5.4 s after #1310, and should stay within a small factor of the console.

## Options

1. **3000 ms for 100,000 lines**, measured with the real binary on the generated corpus of the scan benchmark. About 50 % room over the measurement. Chosen.
2. 2500 ms: only about 25 % room; a slow shared runner would fail it more often.
3. No absolute budget, only the comparison with the base commit (10 % tolerance). Rejected: a slow change that lands in small steps never fails.
4. No budget. Rejected: the check is run before every commit (`CLAUDE.md`), so its speed matters as much as that of a scan.

## Decision

Option 1.

- The budget is `budgets.conventions_check_ms = 3000` in `config/default.toml`, and a row in the table of blueprint 16.1.
- The benchmark `conventions/check_100k_loc` (`tools/bench/benches/conventions.rs`) runs `codeskimr check` on the generated Rust corpus of 100,000 lines, with a data folder of its own, and measures the time of the process; it is entered in `tools/bench/budgets.toml`. It runs with the other benchmarks every night on `main` (ADR 0165), with the tolerance that applies to all of them.
- The generated corpus has few duplicates and short functions, so its time differs from a real project: about 1.2 s for the corpus (median of 10 runs, 4 cores) against about 2 s per 100,000 lines for this repository. The budget is set from the real project, so it leaves a factor of about 2.5 on the corpus; it is not loosened without a new decision.
- The budget can be changed in the dialog "Parameters" like the other budgets (it counts from the next start).

## Consequences

- A new key in `config/default.toml`, the config model and validation, a text for the dialog "Parameters" in German and English, a benchmark target, a row in `docs/benchmarks.md`.
- The MCP path (comparison with the stored state) is not measured on its own; the console check is the proxy. Measuring it needs a running server and can follow with its own decision.
