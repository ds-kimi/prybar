"""Builds a small rigged model from scratch and saves it as .blend and .glb.

Run: blender -b --factory-startup --python-exit-code 3 --python make_blend.py -- <out.blend> <out.glb>

A 0.5 x 0.5 x 2 m column with two bones, two materials (one textured, one
plain), one action (`bend`, 31 frames at 30 fps), one shape key (`bulge`)
and a box named `collision`. No game content, so it can be shared.
Prints one line: PRYBAR_JSON {...}.
"""
import json
import os
import sys

import bpy

ROWS = 5
HALF = 0.25
HEIGHT = 2.0


def column():
    """Rings of four vertices from the ground up, plus both caps."""
    ring = [(-HALF, -HALF), (HALF, -HALF), (HALF, HALF), (-HALF, HALF)]
    verts = [(x, y, HEIGHT * r / (ROWS - 1)) for r in range(ROWS) for x, y in ring]
    faces = [(0, 3, 2, 1), tuple(len(verts) - 4 + i for i in range(4))]
    for r in range(ROWS - 1):
        a, b = r * 4, r * 4 + 4
        faces += [(a + i, a + (i + 1) % 4, b + (i + 1) % 4, b + i) for i in range(4)]
    mesh = bpy.data.meshes.new("body")
    mesh.from_pydata(verts, [], faces)
    uv = mesh.uv_layers.new(name="UVMap")
    for poly in mesh.polygons:
        for loop, at in zip(poly.loop_indices, ((0, 0), (1, 0), (1, 1), (0, 1))):
            uv.data[loop].uv = at
        # The caps get the second material.
        poly.material_index = 1 if poly.index < 2 else 0
    return add(mesh)


def add(data):
    obj = bpy.data.objects.new(data.name, data)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def material(name, image=None, color=(0.8, 0.2, 0.1, 1.0)):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    shader = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    shader.inputs["Base Color"].default_value = color
    if image:
        tex = mat.node_tree.nodes.new("ShaderNodeTexImage")
        tex.image = image
        mat.node_tree.links.new(tex.outputs["Color"], shader.inputs["Base Color"])
    return mat


def stripes():
    """64 x 64: blue and white rows, red left edge, so a flip shows."""
    img = bpy.data.images.new("column_color", 64, 64)
    px = []
    for y in range(64):
        for x in range(64):
            px += (1, 0, 0, 1) if x < 8 else (0.1, 0.2, 0.9, 1) if y % 16 < 8 else (1, 1, 1, 1)
    img.pixels = px
    img.pack()
    return img


def rig(body):
    data = bpy.data.armatures.new("rig")
    arm = add(data)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.object.mode_set(mode="EDIT")
    low = data.edit_bones.new("root")
    low.head, low.tail = (0, 0, 0), (0, 0, HEIGHT / 2)
    top = data.edit_bones.new("top")
    top.head, top.tail = (0, 0, HEIGHT / 2), (0, 0, HEIGHT)
    top.parent = low
    bpy.ops.object.mode_set(mode="OBJECT")
    groups = [body.vertex_groups.new(name=n) for n in ("root", "top")]
    for v in body.data.vertices:
        w = min(max(v.co.z / HEIGHT * 2 - 0.5, 0.0), 1.0)
        for group, weight in zip(groups, (1 - w, w)):
            if weight > 0:
                group.add([v.index], weight, "REPLACE")
    body.parent = arm
    body.modifiers.new("Armature", "ARMATURE").object = arm
    return arm


def animate(arm):
    bone = arm.pose.bones["top"]
    bone.rotation_mode = "QUATERNION"
    for frame, angle in ((0, 0.0), (15, 0.7), (30, 0.0)):
        bone.rotation_quaternion = (1 - angle * angle / 4, angle / 2, 0, 0)
        bone.rotation_quaternion.normalize()
        bone.keyframe_insert("rotation_quaternion", frame=frame)
    arm.animation_data.action.name = "bend"


def main():
    blend, glb = (os.path.abspath(p) for p in sys.argv[sys.argv.index("--") + 1:][:2])
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.fps, scene.frame_start, scene.frame_end = 30, 0, 30
    body = column()
    body.data.materials.append(material("column", stripes()))
    body.data.materials.append(material("cap"))
    body.shape_key_add(name="Basis")
    key = body.shape_key_add(name="bulge")
    # Blender adds a key switched on; a user leaves it at rest.
    key.value = 0.0
    for i in range(8, 12):
        co = body.data.vertices[i].co
        key.data[i].co = (co.x * 1.6, co.y * 1.6, co.z)
    animate(rig(body))
    bpy.ops.mesh.primitive_cube_add(size=1, location=(0, 0, HEIGHT / 2))
    box = bpy.context.object
    box.name = box.data.name = "collision"
    # A little inside the body, so the two never flicker in a render.
    box.scale = (HALF * 1.96, HALF * 1.96, HEIGHT * 0.98)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    bpy.ops.wm.save_as_mainfile(filepath=blend)
    bpy.ops.export_scene.gltf(filepath=glb, export_format="GLB", export_extras=True, export_force_sampling=False)
    print("\nPRYBAR_JSON " + json.dumps({"blend": blend, "glb": glb, "bones": 2, "actions": ["bend"],
                                         "shape_keys": ["bulge"], "materials": ["column", "cap"]}), flush=True)


main()
