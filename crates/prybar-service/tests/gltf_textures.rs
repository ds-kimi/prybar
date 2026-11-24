//! The glTF writer's texture source over a synthetic game tree: VMT keys,
//! a patch material, and a missing one.

#[path = "../../prybar-vtf/tests/support/mod.rs"]
mod vtf_support;

use prybar_gltf::{Alpha, MaterialInfo, Textures};
use prybar_mdl::ir::{Material, ModelIr};
use prybar_service::texture::{GltfTextures, Sources};
use std::path::Path;

fn write(root: &Path, rel: &str, bytes: &[u8]) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

/// `Crate` alpha-tested with a normal map, `Glass` a patch of a
/// translucent material with `$nocull`, `Gone` absent.
fn tree(root: &Path) -> ModelIr {
    let crate_vmt = "VertexLitGeneric { $basetexture \"Models\\Props\\Wood\" \
        $bumpmap models/props/wood_n $alphatest 1 $alphatestreference .25 }";
    write(
        root,
        "materials/models/props/crate.vmt",
        crate_vmt.as_bytes(),
    );
    let glass = "VertexLitGeneric { $basetexture models/props/glass $translucent 1 $nocull 1 }";
    write(root, "materials/models/shared/glass.vmt", glass.as_bytes());
    let patch =
        "patch { include \"materials/models/shared/glass.vmt\" insert { $envmap env_cubemap } }";
    write(root, "materials/models/props/glass.vmt", patch.as_bytes());
    let vtf = vtf_support::vtf(5, 13, (4, 4), 1, &vtf_support::dxt1_red_blue());
    write(root, "materials/models/props/wood.vtf", &vtf);
    write(root, "models/props/crate.mdl", b"");
    ModelIr {
        materials: ["Crate", "Glass", "Gone"]
            .map(|n| Material {
                name: n.into(),
                flags: 0,
            })
            .to_vec(),
        material_dirs: vec!["models\\props\\".into()],
        ..Default::default()
    }
}

#[test]
fn reads_texture_keys_patches_and_reports_missing_materials() {
    let tmp = tempfile::tempdir().unwrap();
    let ir = tree(tmp.path());
    let mdl = tmp.path().join("models/props/crate.mdl");
    let sources = Sources::for_model(&mdl.to_string_lossy(), &[]);
    let mut src = GltfTextures { sources: &sources };
    let wood = src.material(&ir, 0).unwrap();
    assert_eq!(
        wood,
        MaterialInfo {
            base: Some("models/props/wood".into()),
            bump: Some("models/props/wood_n".into()),
            alpha: Alpha::Mask(0.25),
            double_sided: false,
        }
    );
    let glass = src.material(&ir, 1).unwrap();
    assert_eq!(glass.base.as_deref(), Some("models/props/glass"));
    assert_eq!((glass.alpha, glass.double_sided), (Alpha::Blend, true));
    let gone = src.material(&ir, 2).unwrap_err();
    assert!(gone.contains("materials/models/props/gone.vmt"), "{gone}");
    assert!(src.material(&ir, 9).is_err());
    assert!(src.vtf("models/props/wood").is_some());
    assert!(src.vtf("Models\\Props\\Wood.vtf").is_some());
    assert!(src.vtf("models/props/wood_n").is_none());
}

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
