//! The glTF writer's texture source over a synthetic game tree: VMT keys,
//! a patch material, and a missing one.

#[path = "../../prybar-vtf/tests/support/mod.rs"]
mod vtf_support;

use prybar_gltf::{Alpha, MaterialInfo, Textures};
use prybar_mdl::ir::{Material, ModelIr};
use prybar_service::texture::{GltfTextures, Sources};
use std::path::Path;

const VMTS: [(&str, &str); 6] = [
    (
        "props/loop",
        "patch { include materials/models/props/loop.vmt }",
    ),
    (
        "props/leaf",
        "LightmappedGeneric { $basetexture x $alphatest 1 $alphatestreference 0 }",
    ),
    (
        "props/crate",
        "VertexLitGeneric { Proxies { AnimatedTexture { animatedtexturevar \
        $basetexture animatedtextureframenumvar $frame } } $basetexture \"Models\\Props\\Wood\" \
        $bumpmap models/props/wood_n $alphatest 1 $alphatestreference .25 }",
    ),
    (
        "shared/glass",
        "VertexLitGeneric { $basetexture models/props/glass $nocull 0 \
        $bumpmap models/props/glass_ssbump $ssbump 1 }",
    ),
    (
        "props/glass",
        "patch { include \"materials/models/shared/glass.vmt\" \
        insert { $translucent 1 $nocull 1 } replace { $basetexture models/props/glass2 } }",
    ),
    (
        "props/broken",
        "patch { include materials/models/shared/lost.vmt insert { $basetexture m/own } }",
    ),
];

/// `Crate` alpha-tested with a normal map, `Glass` a patch of a
/// translucent material with `$nocull`, `Gone` absent, `Broken` a patch
/// of a missing material.
fn tree(root: &Path) -> ModelIr {
    let write = |root: &Path, rel: &str, bytes: &[u8]| {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    };
    for (rel, text) in VMTS {
        let rel = format!("materials/models/{rel}.vmt");
        write(root, &rel, text.as_bytes());
    }
    let vtf = vtf_support::vtf(5, 13, (4, 4), 1, &vtf_support::dxt1_red_blue());
    write(root, "materials/models/props/wood.vtf", &vtf);
    write(root, "models/props/crate.mdl", b"");
    model()
}

fn model() -> ModelIr {
    ModelIr {
        materials: ["Crate", "Glass", "Gone", "Broken", "Loop", "Leaf"]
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
fn reads_texture_keys_and_patches() {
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
            iris: None,
            alpha: Alpha::Mask(0.25),
            double_sided: false,
            notes: Vec::new(),
            lookup: Vec::new(),
        }
    );
    let glass = src.material(&ir, 1).unwrap();
    assert_eq!(glass.base.as_deref(), Some("models/props/glass2"));
    assert_eq!((glass.alpha, glass.double_sided), (Alpha::Blend, true));
    assert_eq!(glass.bump, None);
    assert_eq!(
        glass.notes,
        vec!["Material Glass: $ssbump is not a normal map; left out"]
    );
}

#[test]
fn reports_missing_materials_and_textures() {
    let tmp = tempfile::tempdir().unwrap();
    let ir = tree(tmp.path());
    let mdl = tmp.path().join("models/props/crate.mdl");
    let sources = Sources::for_model(&mdl.to_string_lossy(), &[]);
    let mut src = GltfTextures { sources: &sources };
    let gone = src.material(&ir, 2).unwrap_err();
    assert!(gone.contains("materials/models/props/gone.vmt"), "{gone}");
    assert!(src.material(&ir, 9).is_err());
    let looped = src.material(&ir, 4).unwrap();
    assert!(looped.lookup[0].contains("cyclic"), "{:?}", looped.lookup);
    assert_eq!(src.material(&ir, 5).unwrap().alpha, Alpha::Mask(0.5));
    let broken = src.material(&ir, 3).unwrap();
    assert_eq!(broken.base.as_deref(), Some("m/own"));
    assert_eq!(
        broken.lookup,
        vec!["Material Broken: patched material materials/models/shared/lost.vmt not found"]
    );
    assert!(src.vtf("models/props/wood").is_ok());
    assert!(src.vtf("Models\\Props\\Wood.vtf").is_ok());
    assert!(src.vtf("models/props/wood_n").is_err());
}
