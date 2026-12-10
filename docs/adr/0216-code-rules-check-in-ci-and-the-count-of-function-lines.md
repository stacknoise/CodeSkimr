# 0216 – The code rules check runs in CI, and one count of function lines

Status: accepted (the product owner chose "CodeSkimr counts, Clippy stays" on the decision card of 2026-12-10). Label `blueprint-change` and `security-sensitive` (it changes a CI workflow). Follow-up of review finding Q-1 of 10 December 2026. It clarifies R-02 (blueprint 3.1) and extends ADR 0161 (severity per rule) and ADR 0176 (baseline).

## Context

`codeskimr check .` is the product's own measure of R-01, R-02 and the literal rule, but CI never ran it. On main (489f7e0) it was red: 10 findings that the baseline does not know (next to 161 known ones), among them 3 functions longer than 40 lines, 4 more complex than 15, 1 with too many parameters and 2 copies of code. Nothing stopped them from getting in.

The same rule, "at most 40 lines per function", is measured twice with different counts:

| Tool | What it counts | Example: a function with 40 lines between the braces |
|---|---|---|
| Clippy `too_many_lines` (`clippy.toml`, Rust only) | the lines between the braces, without blank lines and comments | 40, passes |
| CodeSkimr `CHK-104` (`max_function_lines`, all languages) | from the signature to the closing brace, without blank lines and comments | 42, fails |

So CodeSkimr is stricter by the signature and the closing brace (more for a signature over several lines). Checked on 10 December 2026 with a function of 41 plain statements: Clippy 41, CodeSkimr 43. A function can pass Clippy and fail `check`; the other way round cannot happen. Without a decision, a developer meets this as an unexplained red CI.

## Decision

1. **`codeskimr check --strict` is a CI step.** It runs in the job `architecture` (no new job name, so the ruleset stays as it is) on the whole repository, with the data folder in the temporary folder of the runner. A finding that the baseline of the repository does not know fails the job. `--strict` makes a rule with the severity `warning` (ADR 0161) fail as well.
2. **The main branch has 0 findings outside the baseline.** The 10 findings of 10 December are fixed in the same pull request (no baseline entry added, no threshold changed).
3. **One count: the one of CodeSkimr.** "At most 40 lines per function" (R-02) means the lines from the signature to the closing brace, without blank lines and comments, in every language. It is the count a reader sees on the screen and the only one that exists for TypeScript, Python and the other packs. R-02 in the blueprint gets this sentence.
4. **Clippy stays at 40** (`clippy.toml` unchanged). Its count is the coarser one, it is a second line of defence for Rust, and it can never be stricter than `check`. Raising the threshold of either tool is a loosening and is not done; lowering Clippy to 38 is not needed because `check` is in CI now (see the alternatives).
5. **Known findings stay known.** The baseline (ADR 0176) is the only list of old findings. A pull request that adds an entry says why in its description; the reviewer checks the diff of `.codeskimr-conventions-baseline.toml` like a change of a threshold.

## Alternatives

- **B – Count like Clippy** (only the lines between the braces, in every language). Looser by 2 lines and more, which is a loosening of R-02 and would let known findings disappear without a change of code. Rejected.
- **C – Lower Clippy to 38.** Both tools would then agree for single-line signatures, but not for longer ones, it would turn some of today's code red in the Clippy job, and it would repeat what `check` now does. Rejected.
- **D – A separate job `conventions`.** Cleaner in the list of checks, but needs a change of the ruleset (product owner) before it protects anything. Possible later; the step can move without a change of its text.

## Consequences

- A function that is too long, too complex, a copy of other code or full of literals fails the pull request that adds it, in Rust, TypeScript, Python and the tool scripts alike.
- The job `architecture` needs a build of the CLI (cached by `rust-cache`); expected about 3 to 5 minutes more in the first run, less afterwards.
- Documentation: `docs/ci.md` (the row of `architecture`), `BLUEPRINT.md` R-02 (the count). `CLAUDE.md` rule 4 (`check_conventions` before every commit) is unchanged and now matches what CI does.
