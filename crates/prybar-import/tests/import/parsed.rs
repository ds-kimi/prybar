use prybar_gltf::Units;
use prybar_mdl::ir::{Lod, ModelIr};

use super::roundtrip::exported;
use super::support::read;

/// The parser's sample model, whose bone and mesh data come from bytes.
#[test]
fn parsed_model_comes_back() {
    let ir = prybar_testkit::models::sample();
    let back = read(&exported(&ir, Units::Meters)).unwrap();
    assert_eq!(back.ir.bones[0].name, ir.bones[0].name);
    let count = |ir: &ModelIr| {
        let lods = &ir.body_parts[0].models[0].lods;
        let tris = |l: &Lod| l.meshes.iter().map(|m| m.triangles.len()).sum();
        lods.iter().map(tris).collect::<Vec<usize>>()
    };
    assert_eq!(count(&ir), count(&back.ir));
}
