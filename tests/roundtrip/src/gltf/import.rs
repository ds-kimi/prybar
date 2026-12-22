use super::compare;
use super::paint;
use super::read::{Glb, Scene};
use prybar_import::{import, Import, NoFiles, Options, Origin};
use prybar_service::import::{write_materials, Status, Target, WrittenMaterial};
use prybar_service::texture::{GltfTextures, Sources};
use std::path::Path;

/// Imports `file`, which holds what `sent` became, and compares the model
/// it gives with `sent`. The model is written as glTF again for that: the
/// comparison and its reader know nothing of the importer. A `posed` file
/// must give the same model, and a warning.
pub fn check(
    (sent, glb): (&Scene, &Glb),
    file: &Path,
    (origin, posed): (Origin, bool),
) -> Result<Vec<String>, String> {
    let data = std::fs::read(file).map_err(|e| e.to_string())?;
    let back = import(&data, &mut NoFiles, &Options::default());
    let back = back.map_err(|e| format!("import of {}: {e}", file.display()))?;
    let glb_back = rewritten(&back, &file.with_extension("game"))?;
    let (want, got) = (shape(sent.clone()), shape(Scene::read(&glb_back)?));
    let mut out = compare::diff(&want, &got);
    out.extend(paint::diff(glb, &glb_back)?);
    // Without the record the order of bones is Blender's.
    if origin == Origin::Recorded && want.joint_order != got.joint_order {
        out.push("bones came back in another order".into());
    }
    if back.origin != origin {
        out.push(format!("read as {:?}, not {origin:?}", back.origin));
    }
    let warned = back.report.warnings.iter().any(|w| w.contains("bind pose"));
    if warned != posed {
        out.push(format!("bind pose warning: {warned}, not {posed}"));
    }
    let fixes = back.report.fixes.iter();
    out.extend(fixes.map(|f| format!("changed: {f}")));
    Ok(out)
}

/// `back` as our exporter writes it, with the materials made for it in
/// `game` and no other.
fn rewritten(back: &Import, game: &Path) -> Result<Glb, String> {
    let to = Target {
        out: game,
        sources: &Sources::games(&[]),
        overwrite: false,
    };
    let made = write_materials(back, &to).map_err(|e| e.to_string())?;
    // A checker stays one: the rewritten file draws it again.
    let lost = |m: &&WrittenMaterial| m.status == Status::Missing;
    if made.warnings.len() > made.materials.iter().filter(lost).count() {
        return Err(made.warnings.join("; "));
    }
    let opts = prybar_gltf::Options {
        lods: true,
        ..prybar_gltf::Options::default()
    };
    let sources = Sources::games(&[game.to_owned()]);
    let mut textures = GltfTextures { sources: &sources };
    let doc = prybar_gltf::export_with(&back.ir, &opts, &mut textures);
    let (json, bin) = (doc.json, doc.bin);
    Ok(Glb { json, bin })
}

/// What the import reads so far: no animations or flexes.
fn shape(mut scene: Scene) -> Scene {
    scene.clips.clear();
    // Without the record names are written in lower case, which the
    // engine does not tell apart.
    let lower = |name: &mut String| name.make_ascii_lowercase();
    scene.materials.iter_mut().for_each(lower);
    scene.materials.sort();
    // The armature's own name is the model's, which only the record keeps.
    let bones = scene.joint_order.clone();
    let roots = scene
        .joints
        .iter_mut()
        .filter(|j| !bones.contains(&j.parent));
    roots.for_each(|j| j.parent.clear());
    for piece in &mut scene.pieces {
        piece.shape_keys.clear();
        let names = std::mem::take(&mut piece.materials).into_iter();
        piece.materials = names.map(|n| n.to_ascii_lowercase()).collect();
        let skins = std::mem::take(&mut piece.skins).into_iter();
        piece.skins = skins.map(|s| s.map(|n| n.to_ascii_lowercase())).collect();
        piece.used.iter_mut().for_each(|v| v.shapes.clear());
    }
    scene
}
