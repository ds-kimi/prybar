"""Headless Blender import of a glb/gltf; prints one JSON document.

Run: blender -b --python blender_inspect.py -- <file>
"""
import json
import os
import sys

import bpy

path = sys.argv[sys.argv.index("--") + 1]
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=path)

meshes, bones, groups, shapes = [], 0, 0, 0
verts = tris = 0
for o in bpy.data.objects:
    if o.type == "MESH":
        m = o.data
        m.calc_loop_triangles()
        verts += len(m.vertices)
        tris += len(m.loop_triangles)
        groups += len(o.vertex_groups)
        n = len(m.shape_keys.key_blocks) - 1 if m.shape_keys else 0
        shapes += max(n, 0)
        meshes.append({"name": o.name, "vertices": len(m.vertices), "triangles": len(m.loop_triangles), "vertex_groups": len(o.vertex_groups), "shape_keys": max(n, 0)})
    elif o.type == "ARMATURE":
        bones += len(o.data.bones)

actions = [{"name": a.name, "frames": [a.frame_range[0], a.frame_range[1]]} for a in bpy.data.actions]
images = [{"name": i.name, "size": list(i.size), "has_data": bool(i.has_data or i.packed_file)} for i in bpy.data.images]
print("PRYBAR_JSON " + json.dumps({
    "file": os.path.basename(path),
    "objects": len(bpy.data.objects),
    "meshes": meshes,
    "vertices": verts,
    "triangles": tris,
    "bones": bones,
    "vertex_groups": groups,
    "shape_keys": shapes,
    "actions": actions,
    "images": images,
    "missing_images": [i["name"] for i in images if not i["has_data"]],
}))
