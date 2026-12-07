//! A model with two skin families: materials `a b glass b_alt a2`;
//! family 0 draws `a b glass`, family 1 `a2 b_alt glass`. Sub-model
//! `base` holds slots 0 and 1, `glass_on` slot 2.

use crate::skin::work::extract_with;
use crate::skin::ExtractOptions;
use prybar_mdl::ir::{BodyPart, Lod, LodMesh, Material, Mesh, ModelIr, SubModel, Vertex};
use std::path::{Path, PathBuf};

pub fn ir() -> ModelIr {
    let base = model("base", &[0, 1], &[[0, 1, 2], [1, 2, 3]]);
    let glass = model("glass_on", &[2], &[[0, 1, 3]]);
    let names = ["a", "b", "glass", "b_alt", "a2"];
    let part = BodyPart {
        name: "body".into(),
        base: 1,
        models: vec![base, glass],
    };
    ModelIr {
        materials: (names.iter())
            .map(|n| Material {
                name: (*n).into(),
                flags: 0,
            })
            .collect(),
        material_dirs: vec!["models/t/".into()],
        skins: vec![vec![0, 1, 2], vec![4, 3, 2]],
        body_parts: vec![part],
        ..Default::default()
    }
}

/// One mesh per slot, mesh `i` drawing triangle `tris[i]` of a unit
/// UV square's corners and centre.
fn model(name: &str, slots: &[i32], tris: &[[u32; 3]]) -> SubModel {
    let v = |u, v| Vertex {
        uv: [u, v],
        ..Default::default()
    };
    let meshes = (slots.iter())
        .map(|&material| Mesh {
            material,
            ..Default::default()
        })
        .collect();
    let lod = Lod {
        switch_point: 0.0,
        meshes: tris
            .iter()
            .map(|&t| LodMesh { triangles: vec![t] })
            .collect(),
    };
    SubModel {
        name: name.into(),
        meshes,
        vertices: vec![v(0.0, 0.0), v(1.0, 0.0), v(0.0, 1.0), v(0.5, 0.5)],
        lods: vec![lod],
        ..Default::default()
    }
}

/// Extracts the fixture model into `tmp/work`.
pub fn extracted(tmp: &Path, o: &ExtractOptions) -> PathBuf {
    let (sources, _) = super::tree::tree(tmp);
    let dir = tmp.join("work");
    extract_with(&ir(), &sources, "m.mdl", &dir, o).unwrap();
    dir
}

/// Rewrites a work PNG through `edit`.
pub fn edit(dir: &Path, file: &str, f: fn(&mut image::Rgba<u8>)) {
    let mut img = image::open(dir.join(file)).unwrap().into_rgba8();
    img.pixels_mut().for_each(f);
    img.save(dir.join(file)).unwrap();
}
