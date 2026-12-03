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
# - ADR 0073: nine "unsound" heapless 0.8 advisories (RUSTSEC-2026-0574 to 0582), until 2027-02-28.
# - ADR 0043: paste in the lint workspace (RUSTSEC-2024-0436).
set -euo pipefail

if [ "${1:-}" = "strict" ]; then
  deny=(--deny warnings)
else
  deny=(--deny unmaintained --deny unsound)
fi

heapless=()
for number in 0574 0575 0576 0577 0578 0579 0580 0581 0582; do
  heapless+=(--ignore "RUSTSEC-2026-$number")
done

cargo audit "${deny[@]}" --ignore RUSTSEC-2026-0543 "${heapless[@]}"
cargo audit --file tools/lints/no_literals/Cargo.lock "${deny[@]}" --ignore RUSTSEC-2024-0436
cargo audit --file tools/accuracy/import_scip/Cargo.lock "${deny[@]}" "${heapless[@]}"
