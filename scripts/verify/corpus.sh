#!/bin/sh
# Lists real local models by MDL version into docs/evidence/corpus.json (local only, never committed).
# usage: scripts/verify/corpus.sh [path/to/prybar] [--per-version N] [--scan N]
set -eu
here=$(cd "$(dirname "$0")" && pwd)
bin=${1:-$here/../../target/debug/prybar}
[ $# -gt 0 ] && shift
exec python3 -I "$here/corpus.py" "$bin" "$@"
