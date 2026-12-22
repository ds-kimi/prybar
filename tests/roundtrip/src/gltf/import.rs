use super::compare;
use super::read::{Glb, Scene};
use prybar_import::{import, NoFiles, Options, Origin};
use std::path::Path;

/// Imports `file`, which holds what `sent` became, and compares the model
/// it gives with `sent`. The model is written as glTF again for that: the
/// comparison and its reader know nothing of the importer. A `posed` file
/// must give the same model, and a warning.
pub fn check(
    sent: &Scene,
    file: &Path,
    (origin, posed): (Origin, bool),
) -> Result<Vec<String>, String> {
    let data = std::fs::read(file).map_err(|e| e.to_string())?;
    let back = import(&data, &mut NoFiles, &Options::default());
    let back = back.map_err(|e| format!("import of {}: {e}", file.display()))?;
    let got = shape(rewritten(&back.ir)?);
    let want = shape(sent.clone());
    let mut out = compare::diff(&want, &got);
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

/// `ir` as our exporter writes it.
fn rewritten(ir: &prybar_mdl::ModelIr) -> Result<Scene, String> {
    let opts = prybar_gltf::Options {
        lods: true,
        ..prybar_gltf::Options::default()
    };
    let doc = prybar_gltf::export(ir, &opts);
    let (json, bin) = (doc.json, doc.bin);
    Scene::read(&Glb { json, bin })
}

/// What the import reads so far: no animations, flexes or skins.
fn shape(mut scene: Scene) -> Scene {
    (scene.clips, scene.materials, scene.variants) = Default::default();
    // The armature's own name is the model's, which only the record keeps.
    let bones = scene.joint_order.clone();
    let roots = scene
        .joints
        .iter_mut()
        .filter(|j| !bones.contains(&j.parent));
    roots.for_each(|j| j.parent.clear());
    for piece in &mut scene.pieces {
        (piece.shape_keys, piece.skins) = Default::default();
        piece.used.iter_mut().for_each(|v| v.shapes.clear());
    }
    scene
}
