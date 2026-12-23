"""Headless Blender import of a glb/gltf; prints one JSON document.

Run: blender -b --python blender_inspect.py -- <file> [render.png] [rest]
With a PNG path, also renders the visible meshes (nodes whose glTF
extras say `visible: false` are hidden) from a front-left angle. `rest`
renders the bind pose: Blender otherwise poses the model with whichever
action it imported first, so two files could not be compared.
"""
import json
import os
import sys

import bpy

args = sys.argv[sys.argv.index("--") + 1:]
path = args[0]
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=path)

meshes, bones, groups, shapes = [], 0, 0, 0
verts = tris = 0
# The importer adds a bone-display sphere: not part of the model.
shapes_ = {b.custom_shape for o in bpy.data.objects if o.pose for b in o.pose.bones}
placed = [o for o in bpy.data.objects if o.users_collection and o not in shapes_]
for o in placed:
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
    "objects": len(placed),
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


def render(png):
    """Workbench render with textures, camera framed on visible meshes."""
    from mathutils import Vector
    # The collision mesh of `--physics` would hide the model inside it.
    drawn = [o for o in placed if o.name.split(".")[0] != "collision"]
    shown = [o for o in drawn if o.type == "MESH" and o.get("visible", True)]
    for o in placed:
        if o.type == "MESH" and o not in shown:
            o.hide_render = True
        elif o.type == "ARMATURE" and "rest" in args[2:]:
            o.data.pose_position = "REST"
    bpy.context.view_layer.update()
    graph = bpy.context.evaluated_depsgraph_get()
    # Posed (armature-deformed) vertices: bound_box ignores the skin.
    pts = []
    for o in shown:
        ev = o.evaluated_get(graph)
        pts += [o.matrix_world @ v.co for v in ev.to_mesh().vertices]
        ev.to_mesh_clear()
    if not pts:
        return
    lo = Vector([min(p[i] for p in pts) for i in range(3)])
    hi = Vector([max(p[i] for p in pts) for i in range(3)])
    mid, size = (lo + hi) / 2, max((hi - lo).length, 1e-3)
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    bpy.context.scene.collection.objects.link(cam)
    cam.location = mid + Vector((-0.8, -1.2, 0.6)).normalized() * size * 1.6
    cam.rotation_euler = (mid - cam.location).to_track_quat("-Z", "Y").to_euler()
    cam.data.clip_end = size * 10
    cam.data.clip_start = size / 1000
    scene = bpy.context.scene
    scene.camera = cam
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.color_type = "TEXTURE"
    scene.display.shading.light = "STUDIO"
    # Transparent, so a comparison can tell the model from the empty frame.
    scene.render.film_transparent = True
    scene.render.resolution_x = scene.render.resolution_y = 640
    scene.render.filepath = png
    bpy.ops.render.render(write_still=True)


if len(args) > 1:
    render(args[1])
