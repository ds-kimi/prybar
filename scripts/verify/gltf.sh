#!/bin/sh
# Combined glTF check: Khronos validator + Blender import. Prints one JSON document.
# usage: scripts/verify/gltf.sh <file.glb|file.gltf>
set -eu
[ $# -eq 1 ] || { echo "usage: $0 <file.glb|file.gltf>" >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd)
file=$1
val=$(node "$here/validate.js" "$file" || true)
blend=$(blender -b --python "$here/blender_inspect.py" -- "$file" 2>/dev/null | sed -n 's/^PRYBAR_JSON //p' | tail -1)
[ -n "$blend" ] || blend='{"error":"blender import failed"}'
printf '{"validator":%s,"blender":%s}\n' "$val" "$blend"
