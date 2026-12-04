#!/usr/bin/env bash
# Opens an issue for a failed scheduled run, or adds a comment when one with the label is open
# already (so a failure that lasts for days makes one issue, not one per day).
# Usage: tools/ci/open_issue.sh <label> <title> <body>   (needs GH_TOKEN and GITHUB_REPOSITORY)
set -euo pipefail

label="$1"
title="$2"
body="$3"

# Creating a label that exists already fails, which is fine.
gh label create "$label" --color D93F0B --description "Opened by a scheduled CI run" 2>/dev/null || true

open="$(gh issue list --label "$label" --state open --json number --jq '.[0].number // empty')"
if [ -n "$open" ]; then
  gh issue comment "$open" --body "$body"
else
  gh issue create --label "$label" --title "$title" --body "$body"
fi
