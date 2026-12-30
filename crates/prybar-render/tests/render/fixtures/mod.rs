//! Synthetic models and an in-memory texture source: no game data.
#![allow(dead_code, unused_imports)]

mod barrel;
mod map;
mod parsed;
mod shapes;
mod slanted;

use prybar_mdl::ir::{BodyPart, Lod, LodMesh, Material, Mesh, ModelIr, SubModel, Vertex};

pub use barrel::{barrel, BORE, MUZZLE};
pub use map::{solid, with, Map};
pub use parsed::sample;
pub use shapes::{cube_textures, sliding_cube, sphere};
pub use slanted::slanted;

/// A cube of side 20 centered on the origin, one bone. Material 0 on
/// the -Y face (where HL2 characters look), 1 on +Y, 2 on the rest.
pub fn cube() -> ModelIr {
    let faces: [([f32; 3], usize); 6] = [
        ([0.0, -1.0, 0.0], 0),
        ([0.0, 1.0, 0.0], 1),
        ([1.0, 0.0, 0.0], 2),
        ([-1.0, 0.0, 0.0], 2),
        ([0.0, 0.0, -1.0], 2),
        ([0.0, 0.0, 1.0], 2),
    ];
    let (mut vertices, mut lods) = (Vec::new(), vec![Vec::new(); 3]);
    for (n, m) in faces {
        let base = vertices.len() as u32;
        vertices.extend(quad(n, 10.0));
        lods[m].extend([[base, base + 1, base + 2], [base, base + 2, base + 3]]);
    }
    model(vertices, lods, &["front", "back", "side"])
}

/// The four corners of the face of a cube of half side `h` facing `n`.
fn quad(n: [f32; 3], h: f32) -> Vec<Vertex> {
    let a = n.iter().position(|c| *c != 0.0).unwrap_or(0);
    let (u, v) = ((a + 1) % 3, (a + 2) % 3);
    let corner = |su: f32, sv: f32| {
        let mut p = [0.0; 3];
        (p[a], p[u], p[v]) = (n[a] * h, su * h, sv * h);
        Vertex {
            position: p,
            normal: n,
            uv: [(su + 1.0) * 0.5, (sv + 1.0) * 0.5],
            weights: vec![(0, 1.0)],
        }
    };
    vec![
        corner(-1.0, -1.0),
        corner(1.0, -1.0),
        corner(1.0, 1.0),
        corner(-1.0, 1.0),
    ]
}

/// One body part, one sub-model, one LOD; `tris[m]` are the triangles
/// of material `m`.
pub fn model(vertices: Vec<Vertex>, tris: Vec<Vec<[u32; 3]>>, names: &[&str]) -> ModelIr {
    let materials = names.iter().map(|n| Material {
        name: (*n).into(),
        flags: 0,
    });
    ModelIr {
        name: "test/cube.mdl".into(),
        bones: vec![shapes::root()],
        body_parts: vec![BodyPart {
            name: "body".into(),
            models: vec![sub(vertices, tris)],
            ..BodyPart::default()
        }],
        materials: materials.collect(),
        skins: vec![(0..names.len() as u16).collect()],
        ..ModelIr::default()
    }
}

fn sub(vertices: Vec<Vertex>, tris: Vec<Vec<[u32; 3]>>) -> SubModel {
    let meshes = (0..tris.len()).map(|m| Mesh {
        material: m as i32,
        ..Mesh::default()
    });
    let lod = Lod {
        switch_point: 0.0,
        meshes: tris
            .into_iter()
            .map(|triangles| LodMesh { triangles })
            .collect(),
    };
    SubModel {
        name: "body".into(),
        vertices,
        meshes: meshes.collect(),
        lods: vec![lod],
        ..SubModel::default()
    }
}
