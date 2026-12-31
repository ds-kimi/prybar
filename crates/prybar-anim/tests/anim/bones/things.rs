use prybar_mdl::ir::{BodyPart, Lod, LodMesh, Material, Mesh, ModelIr, SubModel, Vertex};
use prybar_testkit::models::cube;

use super::moving::moving;

type Triangle = [[f32; 3]; 3];

pub const BODY: [[f32; 3]; 2] = [[-20.0, 0.0, 0.0], [20.0, 30.0, 60.0]];
/// Touches nothing, one unit in front of the body.
pub const DOOR: [[f32; 3]; 2] = [[-20.0, -3.0, 0.0], [20.0, -1.0, 60.0]];
pub const KNOB: [[f32; 3]; 2] = [[14.0, -6.0, 28.0], [17.0, -4.0, 31.0]];

/// A cupboard: body, door and knob are boxes, the knob of another material.
/// One bone, off the middle and turned, that moves in `lift`; a layer too.
pub fn cupboard() -> ModelIr {
    thing([
        &[BODY, DOOR].map(|[a, b]| cube(a, b)).concat(),
        &cube(KNOB[0], KNOB[1]),
    ])
}

/// Upright, 60 long, a ring every 5 units, as one piece.
pub fn rope() -> ModelIr {
    let ring = |i: usize| i as f32 * 5.0;
    let all = (0..12).flat_map(|i| cube([4.0, 0.0, ring(i)], [6.0, 2.0, ring(i + 1)]));
    thing([&all.collect::<Vec<_>>(), &[]])
}

fn thing(meshes: [&[Triangle]; 2]) -> ModelIr {
    let mut m = SubModel {
        name: "ref".into(),
        lods: vec![Lod::default()],
        ..SubModel::default()
    };
    for (material, tris) in (0..).zip(meshes) {
        add(&mut m, material, tris);
    }
    let part = BodyPart {
        name: "body".into(),
        models: vec![m],
        ..BodyPart::default()
    };
    let material = |name: &str| Material {
        name: name.into(),
        flags: 0,
    };
    moving(ModelIr {
        version: 48,
        flags: 0x10,
        body_parts: vec![part],
        materials: vec![material("wood"), material("brass")],
        ..ModelIr::default()
    })
}

/// Every triangle has corners of its own, as behind texture seams.
fn add(m: &mut SubModel, material: i32, tris: &[Triangle]) {
    let from = m.vertices.len() as u32;
    let corner = |&position: &[f32; 3]| Vertex {
        position,
        weights: vec![(0, 1.0)],
        ..Vertex::default()
    };
    m.vertices.extend(tris.iter().flatten().map(corner));
    let own = |t: u32| [0, 1, 2].map(|c| from + t * 3 + c);
    m.lods[0].meshes.push(LodMesh {
        triangles: (0..tris.len() as u32).map(own).collect(),
    });
    m.meshes.push(Mesh {
        material,
        ..Mesh::default()
    });
}
