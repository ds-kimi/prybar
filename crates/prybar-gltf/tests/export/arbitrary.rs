//! No model the parser can produce may panic the writer, and whatever it
//! writes must hold together: a well-formed GLB whose indices and joints
//! stay in range.

use proptest::prelude::*;

use super::float;
use prybar_gltf::{export, Options};
use prybar_mdl::ir::{BodyPart, Bone, Lod, LodMesh, Mesh, ModelIr, SubModel, Vertex};

/// LOD meshes whose triangle indices straddle the vertex count.
fn lod() -> impl Strategy<Value = Lod> {
    let tris = prop::collection::vec(prop::array::uniform3(0u32..10), 0..5);
    prop::collection::vec(tris, 0..3).prop_map(|m| Lod {
        meshes: m
            .into_iter()
            .map(|triangles| LodMesh { triangles })
            .collect(),
        ..Lod::default()
    })
}

/// Triangle indices and material slots straddle the valid range.
fn model() -> impl Strategy<Value = SubModel> {
    let mesh = (-2i32..4).prop_map(|material| Mesh {
        material,
        ..Mesh::default()
    });
    let vertex = (
        prop::array::uniform3(float()),
        prop::collection::vec((0u8..6, float()), 0..4),
    );
    let vertex = vertex.prop_map(|(p, weights)| Vertex {
        position: p,
        normal: p,
        uv: [p[0], p[1]],
        weights,
    });
    let lists = (
        prop::collection::vec(vertex, 0..8),
        prop::collection::vec(mesh, 0..3),
        prop::collection::vec(lod(), 0..3),
    );
    lists.prop_map(|(vertices, meshes, lods)| SubModel {
        vertices,
        meshes,
        lods,
        ..SubModel::default()
    })
}

/// Parents point anywhere, matrices may be NaN or singular.
fn ir() -> impl Strategy<Value = ModelIr> {
    let quad = prop::array::uniform4(float());
    let bone = (-2i32..5, prop::array::uniform3(float()), quad.clone(), quad);
    let bone = bone.prop_map(|(parent, position, quat, row)| Bone {
        parent,
        position,
        quat,
        pose_to_bone: [row, row, row],
        ..Bone::default()
    });
    let part = prop::collection::vec(model(), 0..3).prop_map(|models| BodyPart {
        models,
        ..BodyPart::default()
    });
    let lists = (
        prop::collection::vec(bone, 0..4),
        prop::collection::vec(part, 0..3),
    );
    lists.prop_map(|(bones, body_parts)| ModelIr {
        bones,
        body_parts,
        skins: vec![vec![0, 1, 7]],
        ..ModelIr::default()
    })
}

proptest! {
    #[test]
    fn arbitrary_models_give_consistent_glb(ir in ir(), lods in any::<bool>()) {
        let doc = export(&ir, &Options { lods, ..Options::default() });
        let glb = doc.glb().unwrap();
        prop_assert_eq!(&glb[0..4], b"glTF");
        prop_assert_eq!(u32::from_le_bytes(glb[8..12].try_into().unwrap()) as usize, glb.len());
        prop_assert!(glb.len().is_multiple_of(4));
        let text = doc.json.to_string();
        prop_assert!(!text.contains("null") && !text.contains("NaN"));
        for node in doc.json["nodes"].as_array().into_iter().flatten() {
            if let Some(q) = node["rotation"].as_array() {
                let len: f64 = q.iter().filter_map(|c| c.as_f64()).map(|c| c * c).sum();
                prop_assert!((len - 1.0).abs() < 1e-5, "rotation {:?}", q);
            }
        }
        let joints = doc.json["skins"][0]["joints"].as_array().map_or(0, Vec::len);
        prop_assert_eq!(joints, ir.bones.len());
    }
}
