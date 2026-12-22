use std::path::{Path, PathBuf};

use prybar_gltf::{export_with, Alpha, Options, Textures};
use prybar_mdl::ModelIr;
use prybar_service::import::Status;
use prybar_service::texture::{GltfTextures, Sources};
use prybar_vtf::{Image, Vtf};

use super::support::{picture, run, skinned, Painted};

/// The largest difference of any channel.
fn apart(a: &Image, b: &Image) -> u8 {
    assert_eq!((a.width, a.height), (b.width, b.height));
    let pairs = a.rgba.iter().zip(&b.rgba);
    pairs.map(|(x, y)| x.abs_diff(*y)).max().unwrap()
}

fn vtf(root: &Path, path: &str) -> Image {
    let bytes = std::fs::read(root.join(format!("materials/{path}.vtf"))).unwrap();
    Vtf::parse(bytes).unwrap().decode(0).unwrap()
}

/// Names, skins, paths, alpha and pixels of a two-skin model.
#[test]
fn a_model_with_skins_keeps_its_materials() {
    let dir = tempfile::tempdir().unwrap();
    let ir = skinned();
    let glb = export_with(&ir, &Options::default(), &mut Painted)
        .glb()
        .unwrap();
    let (import, report) = run(&glb, dir.path(), false);
    assert_eq!(report.warnings, [""; 0]);
    assert_eq!(report.fixes, [""; 0]);
    assert!(report.materials.iter().all(|m| m.status == Status::Written));
    assert_eq!(import.ir.materials, ir.materials);
    assert_eq!(import.ir.skins, ir.skins);
    let out = dir.path().join("out");
    for path in ["skin_d", "metal_d", "gold_v2_d", "skin_n"] {
        let source = path.replace("gold_v2", "Gold.v2");
        let want = picture(&format!("models/shared/{source}"));
        let got = vtf(&out, &format!("models/shared/{path}"));
        assert!(apart(&want, &got) <= 12, "{path}: {}", apart(&want, &got));
    }
    keys(&import.ir, out);
}

/// Read back the way the preview and the export find materials.
fn keys(ir: &ModelIr, out: PathBuf) {
    let sources = Sources::games(&[out]);
    let mut found = GltfTextures { sources: &sources };
    let info: Vec<_> = (0..3).map(|i| found.material(ir, i).unwrap()).collect();
    assert_eq!(info[0].base.as_deref(), Some("models/shared/skin_d"));
    assert_eq!(info[0].bump.as_deref(), Some("models/shared/skin_n"));
    assert_eq!(
        (info[0].alpha, info[0].double_sided),
        (Alpha::Opaque, false)
    );
    assert_eq!(
        (info[1].alpha, info[1].double_sided),
        (Alpha::Mask(0.25), true)
    );
    assert_eq!(info[2].base.as_deref(), Some("models/shared/gold_v2_d"));
}
