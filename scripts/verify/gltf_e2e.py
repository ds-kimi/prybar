"""Exports real models to glTF and checks each one three ways.

1. Khronos validator: 0 errors.
2. Blender import: per mesh node, vertices / triangles / shape keys equal
   what the glTF itself declares (the importer keeps only the vertices a
   primitive's indices use), bones equal the skin joints, one action per
   animation.
3. `prybar inspect`: bones equal the model's bones, animations equal the
   non-delta sequences, plus those added from `$includemodel` files
   (`included`), unless a note says why one was left out.

Writes `<out>/report.json` and prints one line per model. Optional
`--render` saves a Blender render next to each model for a human look.

usage: python3 -I gltf_e2e.py <prybar> <out dir> [--render] <model ref>...
"""
import json
import os
import re
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))


def glb_json(path):
    with open(path, "rb") as f:
        head = f.read(20)
        size = struct.unpack("<I", head[12:16])[0]
        return json.loads(f.read(size))


def accessor_ints(doc, bin_chunk, index):
    """Values of a scalar index accessor (u8/u16/u32)."""
    acc = doc["accessors"][index]
    view = doc["bufferViews"][acc["bufferView"]]
    start = view.get("byteOffset", 0) + acc.get("byteOffset", 0)
    fmt = {5121: "B", 5123: "H", 5125: "I"}[acc["componentType"]]
    width = struct.calcsize(fmt)
    data = bin_chunk[start:start + width * acc["count"]]
    return struct.unpack("<%d%s" % (acc["count"], fmt), data)


def glb_bin(path):
    with open(path, "rb") as f:
        raw = f.read()
    size = struct.unpack("<I", raw[12:16])[0]
    at = 20 + size
    bsize = struct.unpack("<I", raw[at:at + 4])[0]
    return raw[at + 8:at + 8 + bsize]


def expected(doc, bin_chunk):
    """Per mesh node: what Blender must show after import."""
    out = []
    for node in doc.get("nodes", []):
        if "mesh" not in node:
            continue
        mesh = doc["meshes"][node["mesh"]]
        verts = tris = 0
        for prim in mesh["primitives"]:
            idx = accessor_ints(doc, bin_chunk, prim["indices"])
            verts += len(set(idx))
            # Blender keeps one face per vertex set of a primitive: a
            # double-sided pair (both windings) becomes one face.
            faces = {frozenset(idx[i:i + 3]) for i in range(0, len(idx), 3)}
            tris += sum(1 for f in faces if len(f) == 3)
        shapes = len(mesh["primitives"][0].get("targets", []))
        out.append({"name": node.get("name", ""), "vertices": verts, "triangles": tris, "shape_keys": shapes})
    return out


def run_json(cmd):
    res = subprocess.run(cmd, capture_output=True, text=True)
    try:
        return json.loads(res.stdout)
    except ValueError:
        return {"error": res.stderr.strip()[-400:]}


def compare(name, want, got, problems):
    if want != got:
        problems.append("%s: want %s, got %s" % (name, want, got))


def check_blender(doc, bin_chunk, blend, problems):
    left = list(blend.get("meshes", []))
    for w in expected(doc, bin_chunk):
        g = take(left, w["name"])
        if g is None:
            problems.append("blender: no object %r" % w["name"])
            continue
        for key in ("vertices", "triangles", "shape_keys"):
            compare("%s %s" % (w["name"], key), w[key], g[key], problems)
    joints = len(doc["skins"][0]["joints"]) if doc.get("skins") else 0
    compare("blender bones", joints, blend.get("bones", 0), problems)
    compare("blender actions", len(doc.get("animations", [])), len(blend.get("actions", [])), problems)
    if blend.get("missing_images"):
        problems.append("blender: missing images %s" % blend["missing_images"])


def take(objects, name):
    """Removes and returns the Blender object made from node `name`:
    Blender cuts names to 63 bytes and suffixes repeats with `.001`."""
    short = name.encode()[:63].decode(errors="ignore")
    for i, o in enumerate(objects):
        base = re.sub(r"\.\d{3}$", "", o["name"])
        if o["name"] in (name, short) or base in (name, short):
            return objects.pop(i)
    return None


def check_inspect(doc, info, model, problems):
    notes = model.get("notes", [])
    joints = len(doc["skins"][0]["joints"]) if doc.get("skins") else 0
    if joints:
        compare("joints vs inspect bones", info.get("bones"), joints, problems)
    # "N <what> left out ..." notes name how many sequences were
    # dropped; others (cut, blended, root motion) drop nothing.
    left = sum(int(m.group(1)) for m in (re.match(r"(\d+) .*sequences left out", n) for n in notes) if m)
    added = sum(i["sequences"] for i in model.get("included", []))
    anims, seqs = len(doc.get("animations", [])), info.get("sequences", 0) + added
    # Without bones there is nothing to animate.
    if info.get("bones") and anims + left != seqs:
        problems.append("animations %d + left out %d != sequences %d" % (anims, left, seqs))


def one(prybar, out, ref, render):
    # The whole inner path, so two models named alike do not overwrite.
    inner = ref.rsplit(":", 1)[-1][:-4]
    name = inner.replace("\\", "/").removeprefix("models/").replace("/", "_")
    rep = run_json([prybar, "--json", "export", ref, "-o", os.path.join(out, name), "--flat"])
    models = rep.get("models") or []
    if not models:
        return {"ref": ref, "problems": ["export failed: %s" % json.dumps(rep)[:400]]}
    glb = models[0]["file"]
    notes = models[0].get("notes", [])
    doc, bin_chunk = glb_json(glb), glb_bin(glb)
    info = run_json([prybar, "--json", "inspect", ref])
    val = run_json(["node", os.path.join(HERE, "validate.js"), glb])
    cmd = ["blender", "-b", "--python", os.path.join(HERE, "blender_inspect.py"), "--", glb]
    if render:
        cmd.append(os.path.join(out, name + ".png"))
    blend = blender(cmd)
    problems = []
    if val.get("errors", 1) != 0:
        problems.append("validator: %s" % json.dumps(val.get("messages", val))[:600])
    check_blender(doc, bin_chunk, blend, problems)
    check_inspect(doc, info, models[0], problems)
    return {"ref": ref, "version": info.get("version"), "file": glb, "notes": notes,
            "included": models[0].get("included", []),
            "validator": {k: val.get(k) for k in ("errors", "warnings")},
            "bones": info.get("bones"), "nodes": len(doc.get("meshes", [])),
            "vertices": blend.get("vertices"), "triangles": blend.get("triangles"),
            "shape_keys": blend.get("shape_keys"), "actions": len(blend.get("actions", [])),
            "images": len(blend.get("images", [])), "problems": problems}


def blender(cmd):
    res = subprocess.run(cmd, capture_output=True, text=True)
    for line in reversed(res.stdout.splitlines()):
        if line.startswith("PRYBAR_JSON "):
            # Blender may print on the same line right after ours.
            return json.JSONDecoder().raw_decode(line[len("PRYBAR_JSON "):])[0]
    return {"error": res.stderr[-400:]}


def main():
    args = sys.argv[1:]
    render = "--render" in args
    args = [a for a in args if a != "--render"]
    if len(args) < 3:
        print(__doc__, file=sys.stderr)
        sys.exit(2)
    prybar, out, refs = args[0], args[1], args[2:]
    os.makedirs(out, exist_ok=True)
    results = []
    for ref in refs:
        try:
            r = one(prybar, out, ref, render)
        except Exception as e:  # one broken model must not hide the others
            r = {"ref": ref, "problems": ["checker crashed: %r" % e]}
        results.append(r)
        state = "ok" if not r["problems"] else "FAIL " + "; ".join(r["problems"])[:500]
        print("%s v%s %s" % (ref.rsplit(":", 1)[-1], r.get("version"), state), flush=True)
    with open(os.path.join(out, "report.json"), "w") as f:
        json.dump(results, f, indent=1)
    sys.exit(1 if any(r["problems"] for r in results) else 0)


if __name__ == "__main__":
    main()
