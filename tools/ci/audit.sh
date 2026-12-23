#!/usr/bin/env bash
# cargo audit for the three lock files of the repository (blueprint S-03, ADR 0165).
# Usage: tools/ci/audit.sh [strict]
#
# Without an argument a known vulnerability, an unmaintained crate and an unsound crate fail the
# run; a yanked crate only warns. cargo-audit 0.23.0 knows exactly these kinds of warning:
# unmaintained, unsound and yanked (`cargo audit --help`, option --deny), so nothing but yanked is
# let through. Re-check this when cargo-audit is updated.
# With `strict` every warning fails, yanked crates included (the daily run, deps-daily.yml).
# The time-limited exceptions are listed here once, for all runs:
# - ADR 0069: chrono (RUSTSEC-2026-0543), until 2027-02-28.
# - ADR 0043: paste in the lint workspace (RUSTSEC-2024-0436).
# - ADR 0270: git2 in the lint workspace (RUSTSEC-2026-0706), until 2027-02-28.
set -euo pipefail

if [ "${1:-}" = "strict" ]; then
  deny=(--deny warnings)
else
  deny=(--deny unmaintained --deny unsound)
fi

cargo audit "${deny[@]}" --ignore RUSTSEC-2026-0543
cargo audit --file tools/lints/no_literals/Cargo.lock "${deny[@]}" --ignore RUSTSEC-2024-0436 --ignore RUSTSEC-2026-0706
cargo audit --file tools/accuracy/import_scip/Cargo.lock "${deny[@]}"
