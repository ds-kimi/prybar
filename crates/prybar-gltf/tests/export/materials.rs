//! Materials over an in-memory texture source: found, missing, alpha
//! modes and skin families, each through the validator.

use prybar_gltf::{export_with, Alpha, Options};

use crate::texture_map::{image, source};
use crate::{fixtures, validate};

#[test]
fn found_textures_are_embedded_and_missing_ones_are_checkers() {
    let mut src = source(None);
    let doc = export_with(&fixtures::rig(), &Options::default(), &mut src);
    validate::glb(&doc, "textured");
    let m = &doc.json["materials"];
    assert_eq!(m[0]["pbrMetallicRoughness"]["baseColorTexture"]["index"], 0);
    assert_eq!(m[0]["normalTexture"]["index"], 1);
    assert_eq!(m[1]["pbrMetallicRoughness"]["baseColorTexture"]["index"], 2);
    // Red left half: base keeps green 0, the normal map flips it to 255.
    assert_eq!(&image(&doc, 0)[..4], &[255, 0, 0, 255]);
    assert_eq!(image(&doc, 1)[1], 255);
    assert_eq!(&image(&doc, 2)[..8], &[255, 0, 255, 255, 0, 0, 0, 255]);
    assert_eq!(doc.json["textures"][2]["sampler"], 1);
    assert_eq!(
        doc.notes,
        vec!["Material metal not found; drawn as a checker"]
    );
}

#[test]
fn alpha_modes_and_missing_texture_notes() {
    let mut src = source(Some(Alpha::Mask(0.3)));
    src.mats.get_mut(&0).unwrap().alpha = Alpha::Blend;
    let doc = export_with(&fixtures::rig(), &Options::default(), &mut src);
    validate::glb(&doc, "alpha");
    let m = &doc.json["materials"];
    assert_eq!(m[0]["alphaMode"], "BLEND");
    assert_eq!(m[1]["alphaMode"], "MASK");
    assert!((m[1]["alphaCutoff"].as_f64().unwrap() - 0.3).abs() < 1e-6);
    assert_eq!(
        doc.notes,
        vec!["Texture materials/models/gone.vtf: not found; drawn as a checker"]
    );
}

#[test]
fn skin_families_become_material_variants() {
    let mut ir = fixtures::rig();
    ir.skins = vec![vec![0, 1], vec![1, 0], vec![0, 1]];
    let mut src = source(Some(Alpha::Opaque));
    let doc = export_with(&ir, &Options::default(), &mut src);
    validate::glb(&doc, "variants");
    let names = &doc.json["extensions"]["KHR_materials_variants"]["variants"];
    assert_eq!(names.as_array().unwrap().len(), 3);
    assert_eq!(names[1]["name"], "skin1");
    let prim = &doc.json["meshes"][0]["primitives"][0];
    let maps = &prim["extensions"]["KHR_materials_variants"]["mappings"];
    assert_eq!(
        maps[0],
        serde_json::json!({ "material": 0, "variants": [0, 2] })
    );
    assert_eq!(
        maps[1],
        serde_json::json!({ "material": 1, "variants": [1] })
    );
    assert_eq!(doc.json["extensionsUsed"][0], "KHR_materials_variants");
}

#[test]
fn without_a_lookup_every_material_shares_one_checker() {
    let doc = prybar_gltf::export(&fixtures::rig(), &Options::default());
    assert_eq!(doc.json["images"].as_array().unwrap().len(), 1);
    assert_eq!(
        doc.notes,
        vec!["Materials were not looked up; drawn as a checker"]
    );
    assert!(doc.json["extensions"].is_null());
}
