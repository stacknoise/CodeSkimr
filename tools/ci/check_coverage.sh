#!/usr/bin/env bash
# Reads the summary of `cargo llvm-cov --json --summary-only` and compares the line coverage with
# the target (ADR 0215, blueprint 17.1). Warning only: it prints a GitHub warning and the figure in
# the job summary, and exits 0. Usage: check_coverage.sh <summary.json> <target-percent>
set -euo pipefail

summary="${1:?summary file}"
target="${2:?target percent}"

percent="$(jq -r '.data[0].totals.lines.percent' "$summary")"
line="line coverage of domain and application: ${percent} % (target ${target} %)"

echo "$line"
if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
  echo "$line" >> "$GITHUB_STEP_SUMMARY"
fi
if awk -v p="$percent" -v t="$target" 'BEGIN { exit !(p < t) }'; then
  echo "::warning title=Coverage below the target::${line}"
fi
