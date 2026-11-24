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
        // studiomdl's default ramp: full weight from 1 on.
        targets: [0.0, 1.0, 10.0, 11.0],
        ..Flex::default()
    }];
    Mesh {
        flexes,
        vertex_count: 3,
        ..Mesh::default()
    }
}

#[test]
fn mono_flex_moves_its_vertex_by_weight() {
    let ir = face(0, 0);
    let bind = build(&ir, &Pick::default()).unwrap();
    let mut out = Vec::new();
    apply(&bind, &ir, &[0.5], &mut out);
    assert_eq!(out[8 + 2], 0.5);
    assert_eq!(out[2], 0.0, "other vertices stay");
    // Starts from bind every call; missing descs weigh 0.
    apply(&bind, &ir, &[0.5], &mut out);
    assert_eq!(out[8 + 2], 0.5);
    apply(&bind, &ir, &[], &mut out);
    assert_eq!(out, bind.vertices);
}

#[test]
fn stereo_flex_blends_left_and_right_through_the_ramp() {
    let ir = face(1, 255);
    let bind = build(&ir, &Pick::default()).unwrap();
    let mut out = Vec::new();
    apply(&bind, &ir, &[1.0, 0.25], &mut out);
    assert_eq!(out[8 + 2], 0.25, "right side takes the partner");
    let flex = &ir.body_parts[0].models[0].meshes[0].flexes[0];
    assert_eq!(weight(&[1.0, f32::NAN], flex, 0), 1.0);
    // A split pair on one desc: the low half peaks at 0.5, the high
    // half only starts there.
    let (low, high) = ([0.0, 0.5, 0.5, 0.5], [0.5, 1.0, 1.0, 1.0]);
    assert_eq!((ramp(low, 0.25), ramp(high, 0.25)), (0.5, 0.0));
    assert_eq!((ramp(low, 0.75), ramp(high, 0.75)), (0.0, 0.5));
    assert_eq!(ramp([0.0, 0.0, 2.0, 2.0], 0.0), 0.0);
    assert_eq!(ramp([0.0, 0.0, 2.0, 2.0], 1.0), 1.0);
    assert_eq!(ramp([f32::NAN; 4], 0.0), 0.0);
    assert_eq!(ramp([f32::NEG_INFINITY, 0.0, 1.0, 2.0], 0.0), 0.0);
}
