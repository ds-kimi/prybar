"""Lists real local models grouped by MDL version into docs/evidence/corpus.json (local only).

usage: corpus.py <prybar-bin> [--per-version N] [--scan N]
Scans every *_dir.vpk under the games found by `prybar games`, inspects up to --scan
models per package (spread evenly), keeps N per version plus feature examples
(flexes, skin families, many sequences, bodygroups).
"""
import glob
import json
import os
import subprocess
import sys

BIN = sys.argv[1]
N = int(sys.argv[sys.argv.index("--per-version") + 1]) if "--per-version" in sys.argv else 5
SCAN = int(sys.argv[sys.argv.index("--scan") + 1]) if "--scan" in sys.argv else 300


def run(*args):
    r = subprocess.run([BIN, "--json", *args], capture_output=True, text=True)
    return json.loads(r.stdout) if r.returncode == 0 and r.stdout.strip() else None


def game_roots():
    roots = set()
    for g in (run("games") or {}).get("games", []):
        d = g["game_dir"]
        roots.update([d, os.path.join(os.path.dirname(d), "sourceengine")])
    return sorted(roots)


def candidates(pkg):
    out = run("list", pkg, "--filter", "models/*.mdl", "--limit", "100000")
    paths = [e["path"] for e in (out or {}).get("entries", [])]
    step = max(1, len(paths) // SCAN)
    return paths[::step][:SCAN]


corpus = {}
for root in game_roots():
    for pkg in sorted(glob.glob(os.path.join(root, "*_dir.vpk"))):
        for path in candidates(pkg):
            info = run("inspect", f"{pkg}:{path}")
            if not info:
                continue
            row = {"ref": f"{pkg}:{path}", "bones": info["bones"], "meshes": info["meshes"],
                   "sequences": info["sequences"], "flexes": info["flex_controllers"],
                   "skins": info["skin_families"], "body_parts": info["body_parts"]}
            corpus.setdefault(str(info["version"]), []).append(row)

result = {"versions": {}, "features": {}}
for ver, rows in sorted(corpus.items()):
    result["versions"][ver] = {"scanned": len(rows), "samples": rows[:N]}
allrows = [r for rows in corpus.values() for r in rows]
result["features"] = {
    "flexes": sorted([r for r in allrows if r["flexes"] > 0], key=lambda r: -r["flexes"])[:N],
    "skins": sorted([r for r in allrows if r["skins"] > 1], key=lambda r: -r["skins"])[:N],
    "sequences": sorted(allrows, key=lambda r: -r["sequences"])[:N],
    "bodygroups": sorted([r for r in allrows if r["body_parts"] > 2], key=lambda r: -r["body_parts"])[:N],
}
out = os.path.join(os.path.dirname(__file__), "..", "..", "docs", "evidence", "corpus.json")
os.makedirs(os.path.dirname(out), exist_ok=True)
with open(out, "w") as f:
    json.dump(result, f, indent=1)
print(json.dumps({v: d["scanned"] for v, d in result["versions"].items()}))
