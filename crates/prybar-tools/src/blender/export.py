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
    # A rig from another file keeps its pose, so its modifiers go off too.
    bending = [m for o in objects for m in o.modifiers if m.type == "ARMATURE" and m.show_viewport]
    for modifier in bending:
        modifier.show_viewport = False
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
    for modifier in bending:
        modifier.show_viewport = True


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
    # Which material each slot has in each variant, which are the skins.
    for key in ("gltf2_variant_mesh_data", "gltf2_variant_default_materials"):
        for item in getattr(old, key, ()):
            copy(item, getattr(mesh, key).add())
    if old.library is None:
        old.name = name + ".source"
    mesh.name = name
    for modifier in deforming(obj):
        obj.modifiers.remove(modifier)
    return True


def copy(source, target):
    """The settings of an add-on, whatever it nests in them."""
    for prop in source.bl_rna.properties:
        name, value = prop.identifier, getattr(source, prop.identifier)
        if name == "rna_type" or value is None:
            continue
        if prop.type == "COLLECTION":
            for item in value:
                copy(item, getattr(target, name).add())
        elif prop.type == "POINTER" and not isinstance(value, bpy.types.ID):
            copy(value, getattr(target, name))
        elif not prop.is_readonly:
            setattr(target, name, value)


def show_variants():
    """Blender keeps material variants out of the export, and out of
    reach, until this setting is on: importing a glTF does that, opening a
    file does not."""
    addon = bpy.context.preferences.addons.get("io_scene_gltf2")
    if addon and hasattr(addon.preferences, "KHR_materials_variants_ui"):
        addon.preferences.KHR_materials_variants_ui = True


def turned(action):
    """Whether `action` turns something by angles that are no quaternions."""
    if hasattr(action, "layers"):
        strips = [s for layer in action.layers for s in layer.strips]
        curves = [c for s in strips for bag in s.channelbags for c in bag.fcurves]
    else:
        curves = action.fcurves  # before Blender 4.4
    return any(c.data_path.endswith(("rotation_euler", "rotation_axis_angle")) for c in curves)


def sampled():
    """Whether the keys alone do not say how a bone moves: something else
    moves it too, or its angles are not quaternions, which hold no turn of
    half a circle or more between two keys."""
    if any(turned(a) for a in bpy.data.actions):
        return True
    for obj in bpy.context.scene.objects:
        if obj.type != "ARMATURE":
            continue
        moved = [obj.data, *obj.pose.bones]
        while obj:
            moved.append(obj)
            obj = obj.parent
        for thing in moved:
            data = getattr(thing, "animation_data", None)
            if data and len(data.drivers):
                return True
            if any(not c.mute for c in getattr(thing, "constraints", ())):
                return True
    return False


def drop_widgets(notes):
    """Shapes a control rig draws its bones with are no part of the model,
    but the exporter writes them, hidden or not."""
    rigs = [o for o in bpy.data.objects if o.type == "ARMATURE" and o.pose]
    shapes = {b.custom_shape for rig in rigs for b in rig.pose.bones if b.custom_shape}
    # Where Blender's own importer puts one, which nobody needs to hear of.
    own = bpy.data.collections.get("glTF_not_exported")
    names = sorted(s.name for s in shapes if not (own and s.name in own.objects))
    if names:
        some = ", ".join(names[:5])
        notes.append(f"{len(names)} objects that only draw the rig's bones were left out ({some})")
    for shape in shapes:
        bpy.data.objects.remove(shape)


def main():
    out = sys.argv[sys.argv.index("--") + 1]
    if not bpy.data.filepath:
        raise RuntimeError("the file was not opened")
    if bpy.context.object and bpy.context.object.mode != "OBJECT":
        bpy.ops.object.mode_set(mode="OBJECT")
    notes = []
    show_variants()
    drop_widgets(notes)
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
