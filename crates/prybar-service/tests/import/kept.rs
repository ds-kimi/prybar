// limits: allow fns -- one test per thing that must survive
use std::path::Path;

use prybar_gltf::{export, export_with, Options};
use prybar_service::import::Status;

use super::support::{run, skinned, Painted};

fn put(root: &Path, rel: &str, bytes: &[u8]) {
    let file = root.join(rel);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, bytes).unwrap();
}

/// A material the game has keeps its settings, and a stock texture is
/// never covered by one of the same path.
#[test]
fn what_the_game_has_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    let game = dir.path().join("game");
    put(
        &game,
        "materials/models/test/skin.vmt",
        b"VertexLitGeneric { $phong 1 }",
    );
    put(&game, "materials/models/shared/metal_d.vtf", b"stock");
    let glb = export_with(&skinned(), &Options::default(), &mut Painted);
    let glb = glb.glb().unwrap();
    let (_, report) = run(&glb, dir.path(), false);
    let status: Vec<_> = report.materials.iter().map(|m| m.status).collect();
    assert_eq!(status, [Status::Kept, Status::Written, Status::Written]);
    assert!(report.materials[0].location.is_some());
    let out = dir.path().join("out/materials/models");
    assert!(!out.join("test/skin.vmt").exists());
    let vmt = std::fs::read_to_string(out.join("test/metal.vmt")).unwrap();
    assert!(vmt.contains("\"models/shared/metal_d_2\""), "{vmt}");
    let (_, report) = run(&glb, dir.path(), true);
    assert!(report.materials.iter().all(|m| m.status == Status::Written));
    let vmt = std::fs::read_to_string(out.join("test/metal.vmt")).unwrap();
    assert!(vmt.contains("\"models/shared/metal_d\""), "{vmt}");
}

/// A checker drawn for a missing material is not made into a real one.
#[test]
fn a_material_missing_at_export_is_not_written() {
    let dir = tempfile::tempdir().unwrap();
    let glb = export(&skinned(), &Options::default()).glb().unwrap();
    let (_, report) = run(&glb, dir.path(), true);
    assert!(report.materials.iter().all(|m| m.status == Status::Missing));
    assert_eq!(report.warnings.len(), 3);
    assert!(!dir.path().join("out").exists());
}

/// Two meshes that need the game's material twice: the copy is made from
/// the game's file, not from the little the glTF says.
#[test]
fn a_copy_of_a_game_material_is_the_games() {
    let dir = tempfile::tempdir().unwrap();
    let vmt = b"VertexLitGeneric { $phong 1 }";
    put(
        &dir.path().join("game"),
        "materials/models/test/skin.vmt",
        vmt,
    );
    let mut doc = export_with(&skinned(), &Options::default(), &mut Painted);
    // The second mesh wears the first one's material, in every skin.
    let meshes = doc.json["meshes"].as_array_mut().unwrap();
    let prims = meshes[0]["primitives"].as_array_mut().unwrap();
    prims[1]["material"] = prims[0]["material"].clone();
    prims[1].as_object_mut().unwrap().remove("extensions");
    let (import, report) = run(&doc.glb().unwrap(), dir.path(), false);
    assert_eq!(import.ir.materials[1].name, "skin_skin_copy");
    assert_eq!(report.materials[1].status, Status::Written);
    let copy = dir
        .path()
        .join("out/materials/models/test/skin_skin_copy.vmt");
    assert_eq!(std::fs::read(copy).unwrap(), vmt);
}

/// Even when told to overwrite: a checker never takes the place of a
/// texture that is only missing from the file.
#[test]
fn an_unreadable_image_never_replaces_a_texture() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = export_with(&skinned(), &Options::default(), &mut Painted);
    for image in doc.json["images"].as_array_mut().unwrap() {
        *image = serde_json::json!({ "uri": "gone.png" });
    }
    let (_, report) = run(&doc.glb().unwrap(), dir.path(), true);
    assert!(!report.textures.is_empty());
    assert!(report.textures.iter().all(|t| t.vtf.contains("_missing")));
}

/// A texture of an earlier import keeps its name once it is in the game
/// too: a VMT changed by hand still names it.
#[test]
fn an_installed_texture_keeps_its_name() {
    let dir = tempfile::tempdir().unwrap();
    let glb = export_with(&skinned(), &Options::default(), &mut Painted);
    let glb = glb.glb().unwrap();
    let (_, first) = run(&glb, dir.path(), false);
    for t in &first.textures {
        put(&dir.path().join("game"), &t.vtf, b"installed");
    }
    let (_, second) = run(&glb, dir.path(), false);
    assert_eq!(first.textures, second.textures);
}
