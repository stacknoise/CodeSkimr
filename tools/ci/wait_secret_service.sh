#!/usr/bin/env bash
# Waits until the Secret Service of the current D-Bus session answers a real store and clear, at
# most 60 seconds. gnome-keyring-daemon returns before the service has its default collection, so
# a client that connects at once gets "Unavailable" (issue #2391). Fails if the service never
# answers; nothing is skipped. Needs `secret-tool` (package libsecret-tools).
# Usage: tools/ci/wait_secret_service.sh
set -euo pipefail

attempts=60
for _ in $(seq 1 "$attempts"); do
  if printf probe | secret-tool store --label=ci-probe codeskimr ci-probe \
    && secret-tool clear codeskimr ci-probe; then
    exit 0
  fi
  sleep 1
done
echo "The Secret Service did not answer within $attempts seconds" >&2
exit 1
