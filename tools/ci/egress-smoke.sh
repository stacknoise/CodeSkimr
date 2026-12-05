#!/usr/bin/env bash
# Smoke test of the egress proxy image (ADR 0138, step 3c): it starts in an image without a shell,
# says that it listens, refuses a host that is not on its list with 403 and refuses a start
# without a list. Usage: tools/ci/egress-smoke.sh <image>
set -euo pipefail
image="$1"
if docker run --rm "$image"; then echo "started without arguments"; exit 1; fi
docker run -d --name proxy --network host "$image" --listen 127.0.0.1:3128 --allow allowed.example
trap 'docker rm -f proxy >/dev/null 2>&1 || true' EXIT
sleep 2
answer="$(curl -sS --proxytunnel -x http://127.0.0.1:3128 https://blocked.example/ 2>&1 || true)"
echo "$answer"
grep -q "403" <<<"$answer"
docker logs proxy 2>&1 | grep -q "^listening$"
docker logs proxy 2>&1 | grep -q "refused blocked.example"
