//! glTF export of a real game model with its textures, run by hand.

use prybar_service::texture::{GltfTextures, Sources};

/// Exports a real model with its textures to `PRYBAR_GLB_OUT`; run by
/// hand with `PRYBAR_GAME_DIR` and `PRYBAR_MDL` (`pak_dir.vpk:models/x.mdl`).
#[test]
#[ignore]
fn real_model_exports_with_textures() {
    let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k}"));
    let dir = std::path::PathBuf::from(var("PRYBAR_GAME_DIR"));
    let mdl = var("PRYBAR_MDL");
    let ir = prybar_service::model::open(&mdl).unwrap();
    let sources = Sources::for_model(&mdl, std::slice::from_ref(&dir));
    let mut src = GltfTextures { sources: &sources };
    let doc = prybar_gltf::export_with(&ir, &prybar_gltf::Options::default(), &mut src);
    for n in &doc.notes {
        eprintln!("note: {n}");
    }
    std::fs::write(var("PRYBAR_GLB_OUT"), doc.glb().unwrap()).unwrap();
}
