use prybar_gltf::Units;
use serde_json::json;

use crate::blender::through_blender;
use crate::support::{read, File};

/// A material that met its name in the scene comes back numbered.
#[test]
fn numbered_materials_are_read_plain() {
    let mut file = through_blender(Units::Meters, true);
    file.json["materials"][0]["name"] = json!("skin.001");
    let names = |file: &File| -> Vec<String> {
        let ir = read(file).unwrap().ir;
        ir.materials.into_iter().map(|m| m.name).collect()
    };
    assert_eq!(names(&file), ["skin", "metal"]);
    file.json["materials"][1]["name"] = json!("skin");
    assert_eq!(names(&file), ["skin.001", "skin"], "a real copy stays");
}

/// Offset, quarter turn and scale of the base color texture, on the UV
/// set it names.
#[test]
fn texture_transform_is_applied() {
    let mut file = File::triangle();
    let uv = file.floats(&[1.0, 0.0, 0.0, 1.0, 0.0, 0.0], "VEC2");
    let prim = &mut file.json["meshes"][0]["primitives"][0];
    prim["attributes"]["TEXCOORD_1"] = uv.into();
    prim["material"] = json!(0);
    let turn = std::f64::consts::FRAC_PI_2;
    let transform = json!({ "offset": [0.5, 0.25], "rotation": turn, "scale": [2.0, 3.0] });
    file.json["materials"] = json!([{ "name": "m", "pbrMetallicRoughness": { "baseColorTexture": {
        "index": 0, "texCoord": 1, "extensions": { "KHR_texture_transform": transform } } } }]);
    let back = read(&file).unwrap().ir;
    let got = back.body_parts[0].models[0].vertices.iter().map(|v| v.uv);
    let want = [[0.5, -1.75], [3.5, 0.25], [0.5, 0.25]];
    for (g, w) in got.zip(want) {
        let near = |i: usize| (g[i] - w[i] as f32).abs() < 1e-5;
        assert!(near(0) && near(1), "{g:?} vs {w:?}");
    }
}

/// An invented name never lands on a real one.
#[test]
fn unnamed_materials_stay_apart() {
    let mut file = File::triangle();
    let prim = file.json["meshes"][0]["primitives"][0].clone();
    let with = |m: usize| {
        let mut prim = prim.clone();
        prim["material"] = json!(m);
        prim
    };
    file.json["meshes"][0]["primitives"] = json!([with(0), with(1), with(1)]);
    // Blender's number goes when nothing else has the plain name.
    for name in ["material_1", "material_1.001"] {
        file.json["materials"] = json!([{ "name": name }, {}]);
        let materials = read(&file).unwrap().ir.materials;
        let names: Vec<_> = materials.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["material_1", "material_1_2"]);
    }
}

/// What is left out is said, and lighting starts at the mesh's middle.
#[test]
fn the_report_names_what_is_missing() {
    let mut file = File::triangle();
    file.json["animations"] = json!([{}]);
    file.json["extensionsUsed"] = json!(["KHR_materials_variants"]);
    file.json["meshes"][0]["primitives"][0]["targets"] = json!([{}]);
    let back = read(&file).unwrap();
    assert_eq!(back.report.warnings.len(), 3, "{:?}", back.report.warnings);
    let [x, y, z] = back.ir.illum_position;
    assert!((x - 19.685).abs() < 1e-2 && y.abs() < 1e-3 && (z - 39.37).abs() < 1e-2);
}
