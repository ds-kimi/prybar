"""Headless Blender round trip: imports a glb/gltf and exports it again.

Run: blender -b --factory-startup --python-exit-code 3 \\
       --python blender_roundtrip.py -- <in.glb> <out.glb> [options]

  --fps N       scene frame rate before the import (default 30)
  --defaults    what a user who changes nothing gets: 24 fps scene and
                the exporter's own defaults, instead of the settings
                `prybar import` expects
  --edit FILE   Python file run between import and export (`bpy` is set)
  --probe       adds test extras and empties to the input first, to
                measure what survives (see `add_probe`)
  --posed       bends every bone and saves the file in that pose, without
                animations: node transforms are then not the bind pose
  --blend FILE  also saves the scene as a .blend, before the export

Prints one line: PRYBAR_JSON {...}.
"""
import argparse
import json
import os
import struct
import sys
import tempfile

import bpy

# What `prybar import` asks for. Sampling is off so keys come back as
# they were instead of being resampled at the scene frame rate.
EXPECTED = {
    "export_extras": True,
    "export_force_sampling": False,
    "export_animation_mode": "ACTIONS",
    "export_yup": True,
    "export_skins": True,
    "export_morph": True,
    "export_cameras": False,
    "export_lights": False,
}

PROBE_TEXT = json.dumps({"v": 1, "mixed": [1, "a", None, 2.5], "nested": {"none": None}})
PROBE_AT = [2.0, 3.0, 5.0]


def read_glb(path):
    with open(path, "rb") as f:
        raw = f.read()
    if raw[:4] != b"glTF":
        raise SystemExit("--probe needs a .glb")
    size = struct.unpack("<I", raw[12:16])[0]
    return json.loads(raw[20:20 + size]), raw[20 + size:]


def write_glb(path, doc, rest):
    text = json.dumps(doc).encode()
    text += b" " * (-len(text) % 4)
    with open(path, "wb") as f:
        f.write(b"glTF" + struct.pack("<II", 2, 20 + len(text) + len(rest)))
        f.write(struct.pack("<I", len(text)) + b"JSON" + text + rest)


def add_probe(path, out):
    """Adds to every place extras can sit a JSON string and the same data
    as an object, and one empty under the armature root and one under the
    last joint, both at the same local offset."""
    doc, rest = read_glb(path)
    extras = {"probe_text": PROBE_TEXT, "probe_object": json.loads(PROBE_TEXT)}
    for key in ("scenes", "nodes", "meshes", "materials", "animations"):
        for item in doc.get(key, []):
            item.setdefault("extras", {}).update(extras)
    if doc.get("skins"):
        joints = doc["skins"][0]["joints"]
        children = {c for n in doc["nodes"] for c in n.get("children", [])}
        root = next(i for i in doc["scenes"][0]["nodes"] if "mesh" not in doc["nodes"][i] and i not in children)
        for name, parent in (("probe:root", root), ("probe:bone", joints[-1])):
            doc["nodes"].append({"name": name, "translation": PROBE_AT})
            doc["nodes"][parent].setdefault("children", []).append(len(doc["nodes"]) - 1)
    write_glb(out, doc, rest)


def pose():
    """Each bone by another angle, so no two joints move together."""
    for armature in (o for o in bpy.data.objects if o.type == "ARMATURE"):
        armature.animation_data_clear()
        for i, bone in enumerate(armature.pose.bones):
            bone.rotation_mode = "XYZ"
            bone.rotation_euler = (0.1 + 0.01 * i, 0.0, 0.05)
    bpy.context.view_layer.update()


def options():
    p = argparse.ArgumentParser(prog="blender_roundtrip.py")
    p.add_argument("input")
    p.add_argument("output")
    p.add_argument("--fps", type=int, default=30)
    p.add_argument("--defaults", action="store_true")
    p.add_argument("--edit")
    p.add_argument("--probe", action="store_true")
    p.add_argument("--posed", action="store_true")
    p.add_argument("--blend")
    return p.parse_args(sys.argv[sys.argv.index("--") + 1:])


def roundtrip(o, source):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    if not o.defaults:
        bpy.context.scene.render.fps = o.fps
        bpy.context.scene.render.fps_base = 1.0
    bpy.ops.import_scene.gltf(filepath=source)
    if o.edit:
        with open(o.edit, encoding="utf-8") as f:
            exec(compile(f.read(), o.edit, "exec"), {"bpy": bpy, "__name__": "__main__"})
    settings = {} if o.defaults else dict(EXPECTED)
    if o.posed:
        pose()
        settings.update(export_rest_position_armature=False, export_animations=False)
    if o.blend:
        bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(o.blend))
    bpy.ops.export_scene.gltf(filepath=o.output, export_format="GLB", **settings)
    return settings


def main():
    o = options()
    with tempfile.TemporaryDirectory() as tmp:
        source = o.input
        if o.probe:
            source = os.path.join(tmp, "probe.glb")
            add_probe(o.input, source)
        settings = roundtrip(o, source)
    print("\nPRYBAR_JSON " + json.dumps({
        "input": o.input,
        "output": o.output,
        "bytes": os.path.getsize(o.output),
        "blender": bpy.app.version_string,
        "fps": bpy.context.scene.render.fps,
        "defaults": o.defaults,
        "settings": settings,
        "actions": len(bpy.data.actions),
    }), flush=True)


main()
