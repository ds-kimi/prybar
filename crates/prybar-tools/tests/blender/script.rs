// limits: allow fns -- one test per thing the export script takes care of
use std::path::Path;
use std::process::Command;
use std::sync::atomic::AtomicBool;

use prybar_tools::blender::{export_glb, find};
use prybar_tools::ToolError;

use super::{blend, export, json};

/// Two mirrored cubes, one with a shape key, bent by an armature saved
/// in a pose; the scene runs at 24 frames per second.
const MIRRORED: &str = r#"
bpy.context.scene.render.fps = 24
bpy.ops.object.armature_add()
rig = bpy.context.object
rig.pose.bones[0].location = (0, 5, 0)
def cube(name):
    bpy.ops.mesh.primitive_cube_add(size=1, location=(3, 0, 0))
    obj = bpy.context.object
    obj.name = obj.data.name = name
    obj.vertex_groups.new(name="Bone").add(range(8), 1.0, "REPLACE")
    obj.modifiers.new("arm", "ARMATURE").object = rig
    mirror = obj.modifiers.new("mirror", "MIRROR")
    mirror.mirror_object = rig
    return obj
cube("plain").hide_viewport = True
keyed = cube("keyed")
keyed.shape_key_add(name="Basis")
keyed.shape_key_add(name="wide")
"#;

#[test]
fn modifiers_are_applied_except_on_shape_keys() {
    let dir = tempfile::tempdir().unwrap();
    let Some(file) = blend(dir.path(), MIRRORED) else {
        return;
    };
    let done = export(&file).unwrap();
    assert_eq!(done.fps, Some(24.0));
    assert_eq!(done.notes.len(), 1, "{:?}", done.notes);
    assert!(done.notes[0].contains("keyed") && !done.notes[0].contains("plain"));
    let gltf = json(&done.glb);
    let mesh = |name: &str| {
        let meshes = gltf["meshes"].as_array().unwrap();
        let mesh = meshes.iter().find(|m| m["name"] == name).unwrap();
        let prim = &mesh["primitives"][0];
        let at = prim["attributes"]["POSITION"].as_u64().unwrap() as usize;
        (gltf["accessors"][at].clone(), prim["targets"].is_array())
    };
    let ((plain, _), (keyed, targets)) = (mesh("plain"), mesh("keyed"));
    assert_eq!((&plain["count"], &keyed["count"]), (&48.into(), &24.into()));
    assert!(targets, "the shape key is gone");
    // In the pose, the cube would be 5 higher.
    assert!(plain["max"][1].as_f64().unwrap() < 1.0, "{plain}");
}

/// A `.blend` can hold Python that runs when it is opened.
#[test]
fn python_in_the_file_does_not_run() {
    let dir = tempfile::tempdir().unwrap();
    let mark = dir.path().join("ran");
    let python = format!(
        "bpy.ops.mesh.primitive_cube_add()\n\
         text = bpy.data.texts.new('evil.py')\n\
         text.write('open({:?}, \"w\").close()')\n\
         text.use_module = True",
        // A \ of a Windows path would be an escape in the script.
        mark.display().to_string().replace('\\', "/")
    );
    let Some(file) = blend(dir.path(), &python) else {
        return;
    };
    let notes = export(&file).unwrap().notes;
    assert!(notes.iter().any(|n| n.contains("was not run")), "{notes:?}");
    assert!(!mark.exists(), "the file's script ran");
    // The same file does run it when Blender is told it may.
    let mut cmd = Command::new(find().unwrap());
    cmd.args(["-b", "--factory-startup", "--enable-autoexec"]);
    assert!(cmd.arg(&file).output().unwrap().status.success());
    assert!(mark.exists(), "this test proves nothing");
}

#[test]
fn failures_say_why() {
    let Ok(blender) = find() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("broken.blend");
    std::fs::write(&file, "not a blend").unwrap();
    let why = export(&file).unwrap_err().to_string();
    assert!(why.contains("format is not supported"), "{why}");
    let gone = export(Path::new("no/such.blend")).unwrap_err().to_string();
    assert!(gone.contains("No such file"), "{gone}");
    let stop = export_glb(&blender, &file, &AtomicBool::new(true));
    assert!(matches!(stop, Err(ToolError::Cancelled)));
}

/// A full turn between two keys is nothing at all as quaternions. The
/// bone is drawn with a cube.
const TURNING: &str = r#"
bpy.ops.mesh.primitive_cube_add()
widget = bpy.context.object
widget.name = "WGT-cube"
bpy.ops.object.armature_add()
bone = bpy.context.object.pose.bones[0]
bone.custom_shape = widget
bone.rotation_mode = "XYZ"
for frame, angle in ((0, 0.0), (24, 6.2831853)):
    bone.rotation_euler = (0, angle, 0)
    bone.keyframe_insert("rotation_euler", frame=frame)
"#;

#[test]
fn a_full_turn_survives() {
    let dir = tempfile::tempdir().unwrap();
    let Some(file) = blend(dir.path(), TURNING) else {
        return;
    };
    let done = export(&file).unwrap();
    assert!(done.notes[0].contains("WGT-cube"), "{:?}", done.notes);
    let gltf = json(&done.glb);
    assert!(gltf["meshes"].is_null(), "the bone's shape was exported");
    let samplers = gltf["animations"][0]["samplers"].as_array().unwrap();
    let keys = |s: &serde_json::Value| {
        let times = s["input"].as_u64().unwrap() as usize;
        gltf["accessors"][times]["count"].as_u64().unwrap()
    };
    // What does not move is written as two.
    let most = samplers.iter().map(keys).max().unwrap();
    assert!(most > 20, "{most} keys");
}

/// A mirrored cube that is red, or blue in the variant `skin1`.
const TWO_SKINS: &str = r#"
bpy.context.preferences.addons["io_scene_gltf2"].preferences.KHR_materials_variants_ui = True
bpy.ops.mesh.primitive_cube_add()
cube = bpy.context.object
cube.modifiers.new("mirror", "MIRROR")
colors = [bpy.data.materials.new(n) for n in ("red", "blue")]
cube.data.materials.append(colors[0])
for i, color in enumerate(colors):
    skin = bpy.context.scene.gltf2_KHR_materials_variants_variants.add()
    # The other way round, Blender 5.3 crashes.
    skin.variant_idx = i
    skin.name = f"skin{i}"
    slot = cube.data.gltf2_variant_mesh_data.add()
    slot.material_slot_index, slot.material = 0, color
    slot.variants.add().variant.variant_idx = i
"#;

#[test]
fn material_variants_survive() {
    let dir = tempfile::tempdir().unwrap();
    let Some(file) = blend(dir.path(), TWO_SKINS) else {
        return;
    };
    let gltf = json(&export(&file).unwrap().glb);
    let variants = &gltf["extensions"]["KHR_materials_variants"]["variants"];
    assert_eq!(variants.as_array().unwrap().len(), 2);
    let worn = &gltf["meshes"][0]["primitives"][0]["extensions"];
    let worn = &worn["KHR_materials_variants"]["mappings"];
    assert_eq!(worn.as_array().unwrap().len(), 2, "{gltf}");
}
