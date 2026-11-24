use prybar_mdl::ir::ModelIr;
use prybar_scene::mesh::{self, Pick};
use serde_json::Value;

use super::State;
use crate::geometry;

/// The vertex accessors of choice `at`, shared by its first `lods` LODs
/// (every LOD indexes the same full vertex list). Tangents are built
/// from the triangles of all of them, and written when any of their
/// materials has a normal map, so a vertex only a lower LOD uses still
/// gets a real one.
pub fn attributes(
    ir: &ModelIr,
    at: (usize, usize),
    (lods, bones): (usize, usize),
    st: &mut State<'_>,
) -> Option<Value> {
    let mut base = mesh::single(ir, at, &Pick::default());
    let (mut indices, mut parts) = (Vec::new(), Vec::new());
    for lod in 0..lods {
        let pick = Pick {
            lod,
            ..Pick::default()
        };
        let scene = mesh::single_indices(ir, at, &pick);
        indices.extend(scene.indices);
        parts.extend(scene.parts);
    }
    let tangents = st.mats.normal_mapped(ir, &parts, &mut st.buf);
    base.indices = indices;
    geometry::attributes(&base, (bones, tangents), &mut st.buf)
}
