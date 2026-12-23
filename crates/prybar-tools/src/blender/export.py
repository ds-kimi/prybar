"""Exports the open .blend as the GLB `prybar import` reads.

Run by prybar: blender -b --factory-startup --disable-autoexec <file>
    --python-exit-code 3 --python-expr <this> -- <out.glb>

Nothing is saved: what changes here is gone when Blender exits.
Prints one line: PRYBAR_JSON {"fps": ..., "notes": [...]}.
"""
import json
import sys

import bpy

SETTINGS = {
    "export_format": "GLB",
    "export_extras": True,
    "export_animation_mode": "ACTIONS",
    "export_yup": True,
    "export_skins": True,
    "export_morph": True,
    "export_cameras": False,
    "export_lights": False,
    "use_active_scene": True,
}


def deforming(obj):
    """Modifiers that change the mesh itself; the armature is exported."""
    return [m for m in obj.modifiers if m.show_viewport and m.type != "ARMATURE"]


def shown(obj):
    """Blender does not compute the modifiers of hidden objects, which the
    exporter writes all the same."""
    obj.hide_viewport = False
    if obj.name in bpy.context.view_layer.objects:
        obj.hide_set(False)


def bake(notes):
    """Applies modifiers. The exporter can too, but then drops the shape
    keys of every mesh; here only a mesh that has some keeps its modifiers
    out, as Blender cannot apply them to it."""
    objects = [o for o in bpy.context.scene.objects if o.type == "MESH" and deforming(o)]
    keyed = [o.name for o in objects if o.data.shape_keys]
    if keyed:
        notes.append("Modifiers were left out of meshes with shape keys: " + ", ".join(keyed))
    objects = [o for o in objects if not o.data.shape_keys]
    if not objects:
        return
    armatures = [(a, a.pose_position) for a in bpy.data.armatures if a.library is None]
    for armature, _ in armatures:
        armature.pose_position = "REST"
    for obj in objects:
        if obj.library is None:
            shown(obj)
    bpy.context.view_layer.update()
    graph = bpy.context.evaluated_depsgraph_get()
    # All before any is replaced: a modifier may read another object.
    made = [(o, computed(o, graph)) for o in objects]
    left = [o.name for o, mesh in made if not (mesh and replace(o, mesh))]
    if left:
        notes.append("Modifiers could not be applied to: " + ", ".join(left))
    for armature, position in armatures:
        armature.pose_position = position


def computed(obj, graph):
    done = obj.evaluated_get(graph)
    if not done.is_evaluated:
        return None
    return bpy.data.meshes.new_from_object(done, preserve_all_data_layers=True, depsgraph=graph)


def replace(obj, mesh):
    old, name = obj.data, obj.data.name
    try:
        obj.data = mesh
    except (AttributeError, RuntimeError, TypeError):
        return False  # it belongs to another file
    for key in old.keys():
        if key not in mesh:
            mesh[key] = old[key]
    if old.library is None:
        old.name = name + ".source"
    mesh.name = name
    for modifier in deforming(obj):
        obj.modifiers.remove(modifier)
    return True


def sampled():
    """Whether the keys alone do not say how a bone moves: something else
    moves it too, or its angles are not quaternions, which hold no turn of
    half a circle or more between two keys."""
    for obj in bpy.context.scene.objects:
        if obj.type != "ARMATURE":
            continue
        if any(d.animation_data and len(d.animation_data.drivers) for d in (obj, obj.data)):
            return True
        owners = [obj, *obj.pose.bones]
        if any(not c.mute for owner in owners for c in owner.constraints):
            return True
        if len(bpy.data.actions) and any(b.rotation_mode != "QUATERNION" for b in obj.pose.bones):
            return True
    return False


def main():
    out = sys.argv[sys.argv.index("--") + 1]
    if not bpy.data.filepath:
        raise RuntimeError("the file was not opened")
    if bpy.context.object and bpy.context.object.mode != "OBJECT":
        bpy.ops.object.mode_set(mode="OBJECT")
    notes = []
    bake(notes)
    settings = dict(SETTINGS, export_force_sampling=sampled())
    # Older versions lack some; their exporters do the same without.
    known = bpy.ops.export_scene.gltf.get_rna_type().properties.keys()
    settings = {k: v for k, v in settings.items() if k in known}
    if "FINISHED" not in bpy.ops.export_scene.gltf(filepath=out, **settings):
        raise RuntimeError("the glTF export was cancelled")
    if bpy.app.autoexec_fail:
        notes.append(
            "Python in the file was not run, so what its drivers or scripts move may be in the wrong place "
            f"({bpy.app.autoexec_fail_message}). If you trust the file, export a GLB from Blender yourself"
        )
    render = bpy.context.scene.render
    print("\nPRYBAR_JSON " + json.dumps({"fps": render.fps / render.fps_base, "notes": notes}), flush=True)


main()
