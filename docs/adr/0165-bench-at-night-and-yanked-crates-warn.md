# 0165 – Benchmarks at night, yanked crates only warn, merge queue prepared

Status: accepted (decision card of Anton, 2026-12-03: "bench nachts, deps-yanked weich" and "Beides vorbereiten"). Label `blueprint-change`.

## Context

The analysis of rc.12 (2026-12-02) showed that one CI run takes 43 minutes in the median and that every merge to `main` starts a new run for the open pull requests. `bench` is the longest job (median 27 minutes, once 71) and a micro benchmark on a shared runner: it was red by noise on a pull request that only changed the UI. The check `deps` was red for about three hours on every pull request because a crate (pin-project-lite 0.2.17) was yanked by its author, which has nothing to do with the change under review.

Two rules were stricter than their purpose needs: blueprint 17.3 item 9 (benchmarks against the baseline in every PR) and S-03 as implemented (`cargo audit --deny warnings` and `yanked = "deny"` in `deny.toml`, which says that loosening needs an ADR).

## Decision

1. **Benchmarks run every night on `main`** (`bench-nightly.yml`, 02:17 UTC, also on request). The base is the last commit that is at least a day old; `tools/bench/ci.sh` is unchanged, so tolerance (10 %) and budgets (blueprint 16.1) are **not loosened**: only the moment of the measurement moves. A failure opens an issue with the label `bench-regression`, or comments on the one that is open. In a pull request and in the merge queue the job `bench` of `ci.yml` is skipped (it still runs on `workflow_dispatch`); a skipped job counts as passed, so the ruleset keeps working until the product owner takes `bench` out of the required checks.
2. **A yanked crate only warns** in the check `deps`. `deny.toml` gets `yanked = "warn"`. `tools/ci/audit.sh` runs `cargo audit` for the three lock files with `--deny unmaintained --deny unsound`; a known vulnerability (RUSTSEC) always fails, as before. The exceptions of ADR 0043, 0069 and 0073 move from `ci.yml` into this one script, so the list exists once.
3. **A daily strict run** (`deps-daily.yml`, 04:43 UTC): `tools/ci/audit.sh strict` (every warning fails, yanked crates included) and `cargo deny` for the three workspaces. A failure opens an issue with the label `deps-yanked`.
4. **The merge queue is prepared**: `ci.yml` also reacts to `merge_group` (`checks_requested`). Every job runs for the queue; `pr-title` is skipped there (the title was checked on the pull request). Switching the queue on is a change of the ruleset and is done by the product owner (CLAUDE.md rule 5).

## Consequences

- Blueprint 16.1 and 17.3 (items 9 and 10) say it: benchmarks nightly, yanked crates warn.
- A budget breach is found up to a day later and by a commit range, not by a single pull request; the issue names the range. The price is accepted for 27 minutes less on every pull request and no noise on unrelated pull requests.
- A yanked crate stays visible (warning in `deps`, issue within a day) and is fixed in one pull request without a blocked queue. A crate that is yanked because of a vulnerability is reported by RUSTSEC and still blocks.
- Open for the product owner after the merge: take `bench` out of the required checks (optional), switch on the merge queue in the ruleset. The Code scanning check (CodeQL, if the default setup is used) does not run for `merge_group`; if it is required, it must be taken out of the queue's required checks or moved to an advanced setup with a `merge_group` trigger.
- The pages of the manual (`manual:screens`) are a separate decision (draft ADR, not part of this one).
