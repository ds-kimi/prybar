use proptest::prelude::*;

use super::float;
use prybar_mdl::ir::{BodyPart, Flex, Lod, LodMesh, Mesh, SubModel, Vertex, VertexDelta};

fn vertex() -> impl Strategy<Value = Vertex> {
    let parts = (prop::array::uniform3(float()), any::<u8>(), float());
    parts.prop_map(|(p, b, w)| Vertex {
        position: p,
        normal: p,
        weights: vec![(b, w)],
        ..Vertex::default()
    })
}

pub fn part() -> impl Strategy<Value = BodyPart> {
    let tri = prop::array::uniform3(0u32..12);
    let lod = prop::collection::vec(prop::collection::vec(tri, 0..6), 0..3).prop_map(|m| Lod {
        meshes: m
            .into_iter()
            .map(|triangles| LodMesh { triangles })
            .collect(),
        ..Lod::default()
    });
    let model = (
        prop::collection::vec(vertex(), 0..10),
        prop::collection::vec(mesh(), 0..3),
        prop::collection::vec(lod, 0..3),
    )
        .prop_map(|(vertices, meshes, lods)| SubModel {
            vertices,
            meshes,
            lods,
            ..SubModel::default()
        });
    prop::collection::vec(model, 0..3).prop_map(|models| BodyPart {
        models,
        ..BodyPart::default()
    })
}

/// Material slots, vertex offsets and flex descs all straddle the valid
/// range so out-of-range lookups get exercised.
fn mesh() -> impl Strategy<Value = Mesh> {
    let deltas = prop::collection::vec(delta(), 0..6);
    let targets = prop::array::uniform4(float());
    let flex =
        (-2i32..4, -2i32..4, deltas, targets).prop_map(|(desc, partner, deltas, targets)| Flex {
            desc,
            partner,
            deltas,
            targets,
            ..Flex::default()
        });
    let at = (-2i32..4, -2i32..8, -2i32..12);
    (at, prop::collection::vec(flex, 0..3)).prop_map(
        |((material, vertex_offset, vertex_count), flexes)| Mesh {
            material,
            vertex_offset,
            vertex_count,
            flexes,
            ..Mesh::default()
        },
    )
}

fn delta() -> impl Strategy<Value = VertexDelta> {
    let parts = (0u16..12, any::<u8>(), prop::array::uniform3(float()));
    parts.prop_map(|(index, side, p)| VertexDelta {
        index,
        side,
        position: p,
        normal: p,
        ..VertexDelta::default()
    })
}
