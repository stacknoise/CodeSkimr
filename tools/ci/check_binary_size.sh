#!/usr/bin/env bash
# Fails when the release program is larger than the budget `budgets.binary_size_mb` of
# config/default.toml (blueprint 16.1 and 16.2, "Binary size < 60 MB").
# Usage: tools/ci/check_binary_size.sh [warn] [path-to-binary]   (run from the repository root, after
# `cargo build --release`; the default path is target/release/codeskimr).
# With `warn` an exceeded budget is reported as a warning and the exit code stays 0 (see ci.yml for
# why the CI runs it this way for now); without it the check fails.
# A megabyte here is 1 MiB (1048576 bytes), the unit the size of the file is reported in on all
# systems; the size is read from the file, so the check needs no tool besides `stat`.
set -euo pipefail

mode="fail"
if [ "${1:-}" = "warn" ]; then
  mode="warn"
  shift
fi
binary="${1:-target/release/codeskimr}"
config="config/default.toml"
bytes_per_mb=1048576

budget_mb=$(sed -n 's/^binary_size_mb *= *\([0-9][0-9]*\).*/\1/p' "${config}")
if [ -z "${budget_mb}" ]; then
  echo "::error::budgets.binary_size_mb not found in ${config}"
  exit 1
fi
if [ ! -f "${binary}" ]; then
  echo "::error::${binary} not found; build it first with cargo build --release"
  exit 1
fi

size=$(stat -c %s "${binary}" 2>/dev/null || stat -f %z "${binary}")
limit=$((budget_mb * bytes_per_mb))
echo "${binary}: ${size} bytes ($((size / bytes_per_mb)) MiB), budget ${budget_mb} MiB (${limit} bytes)"
if [ "${size}" -ge "${limit}" ]; then
  message="The program is ${size} bytes, the budget budgets.binary_size_mb is ${budget_mb} MiB. See docs/benchmarks.md."
  if [ "${mode}" = "warn" ]; then
    echo "::warning::${message}"
    exit 0
  fi
  echo "::error::${message}"
  exit 1
fi
