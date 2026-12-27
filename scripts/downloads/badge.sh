#!/bin/sh
# Prints the shields.io endpoint JSON of the README's downloads badge.
# Only archives count, not checksums and signatures, and each one starts at
# one download that is not a person's, so one is taken off.
set -eu
repo="${1:-ds-kimi/prybar}"
counts=$(gh api "repos/$repo/releases" --paginate \
  --jq '.[].assets[] | select(.name | test("\\.(zip|tar\\.gz)$")) | [.download_count - 1, 0] | max')
total=$(printf '%s\n' "$counts" | awk '{ n += $1 } END { print n + 0 }')
printf '{"schemaVersion":1,"label":"downloads","message":"%s","color":"brightgreen"}\n' "$total"
