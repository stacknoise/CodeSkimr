#!/usr/bin/env bash
# Fails when the release program has grown more than `growth_percent` over the reference size in
# tools/ci/binary-size-reference.toml (ADR 0222, blueprint 16.1). There is no absolute size limit.
# Usage: tools/ci/check_binary_size.sh [path-to-binary]   (run from the repository root, after
# `npm run build` in web/ and `cargo build --release -p codeskimr`: the size only means something
# with the UI inside; the default path is target/release/codeskimr).
set -euo pipefail

binary="${1:-target/release/codeskimr}"
reference="tools/ci/binary-size-reference.toml"
percent_base=100

read_key() {
  sed -n "s/^$1 *= *\([0-9][0-9]*\).*/\1/p" "${reference}"
}

bytes=$(read_key bytes)
growth=$(read_key growth_percent)
if [ -z "${bytes}" ] || [ -z "${growth}" ]; then
  echo "::error::bytes or growth_percent not found in ${reference}"
  exit 1
fi
if [ ! -f "${binary}" ]; then
  echo "::error::${binary} not found; build it first with cargo build --release"
  exit 1
fi

size=$(stat -c %s "${binary}" 2>/dev/null || stat -f %z "${binary}")
limit=$((bytes * (percent_base + growth) / percent_base))
echo "${binary}: ${size} bytes, reference ${bytes} bytes, limit ${limit} bytes (+${growth} %)"
if [ "${size}" -gt "${limit}" ]; then
  echo "::error::The program is ${size} bytes, more than ${growth} % over the reference ${bytes}. If the growth is intended, set bytes in ${reference} and say why in the pull request (ADR 0222)."
  exit 1
fi
