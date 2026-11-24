use prybar_mdl::ir::{BodyPart, Flex, Lod, LodMesh, Mesh, ModelIr, SubModel, Vertex, VertexDelta};

use super::*;
use crate::mesh::{build, Pick};

/// One triangle; flex 0 lifts vertex 1 by one unit, stereo partner 1
/// lifts it on the right side only.
fn face(partner: i32, side: u8) -> ModelIr {
    let model = SubModel {
        vertices: vec![Vertex::default(); 3],
        meshes: vec![lifting(partner, side)],
        lods: vec![Lod {
            meshes: vec![LodMesh {
                triangles: vec![[0, 1, 2]],
            }],
            ..Lod::default()
        }],
        ..SubModel::default()
    };
    let part = BodyPart {
        models: vec![model],
        ..BodyPart::default()
    };
    ModelIr {
        body_parts: vec![part],
        ..ModelIr::default()
    }
}

/// A mesh with one flex: a real delta and one past the model's end.
fn lifting(partner: i32, side: u8) -> Mesh {
    let delta = VertexDelta {
        index: 1,
        side,
        position: [0.0, 0.0, 1.0],
        ..VertexDelta::default()
    };
    let stray = VertexDelta {
        index: 900,
        ..delta.clone()
    };
    let flexes = vec![Flex {
        desc: 0,
        partner,
        deltas: vec![delta, stray],
        ..Flex::default()
    }];
    Mesh {
        flexes,
        ..Mesh::default()
    }
}

#[test]
fn mono_flex_moves_its_vertex_by_weight() {
    let ir = face(0, 0);
    let mut scene = build(&ir, &Pick::default()).unwrap();
    apply(&mut scene, &ir, &[0.5]);
    assert_eq!(scene.vertices[8 + 2], 0.5);
    assert_eq!(scene.vertices[2], 0.0, "other vertices stay");
    // Out-of-range descs and the out-of-range delta are ignored.
    apply(&mut scene, &ir, &[]);
    assert_eq!(scene.vertices[8 + 2], 0.5);
}

#[test]
fn stereo_flex_blends_left_and_right() {
    let ir = face(1, 255);
    let mut scene = build(&ir, &Pick::default()).unwrap();
    apply(&mut scene, &ir, &[1.0, 0.25]);
    assert_eq!(scene.vertices[8 + 2], 0.25, "right side takes the partner");
    let flex = &ir.body_parts[0].models[0].meshes[0].flexes[0];
    assert_eq!(weight(&[1.0, f32::NAN], flex, 0), 1.0);
}
