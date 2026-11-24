"""Writes a Blender-exported cube glb: blender -b --python make_sample.py -- <out.glb>"""
import sys

import bpy

out = sys.argv[sys.argv.index("--") + 1]
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.mesh.primitive_cube_add()
bpy.ops.export_scene.gltf(filepath=out, export_format="GLB")
