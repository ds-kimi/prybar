use proptest::prelude::*;
use prybar_mdl::ir::{BodyPart, Flex, Lod, LodMesh, Mesh, SubModel, Vertex, VertexDelta};

pub fn float() -> impl Strategy<Value = f32> + Clone {
    prop_oneof![
        -10.0f32..10.0,
        Just(f32::NAN),
        Just(f32::INFINITY),
        Just(0.0)
    ]
}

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
    let delta =
        (0u16..12, any::<u8>(), prop::array::uniform3(float())).prop_map(|(index, side, p)| {
            VertexDelta {
                index,
                side,
                position: p,
                normal: p,
                ..VertexDelta::default()
            }
        });
    let flex = (-2i32..4, -2i32..4, prop::collection::vec(delta, 0..6)).prop_map(
        |(desc, partner, deltas)| Flex {
            desc,
            partner,
            deltas,
            ..Flex::default()
        },
    );
    (-2i32..4, -2i32..8, prop::collection::vec(flex, 0..3)).prop_map(
        |(material, vertex_offset, flexes)| Mesh {
            material,
            vertex_offset,
            flexes,
            ..Mesh::default()
        },
    )
}
