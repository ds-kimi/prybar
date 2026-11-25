use prybar_mdl::ir::ModelIr;
use prybar_scene::mesh::{self, Pick};
use serde_json::Value;

use super::State;
use crate::geometry;

/// The vertex accessors of choice `at`, shared by its first `lods` LODs
/// (every LOD indexes the same full vertex list). TANGENT is written
/// when any of their materials has a normal map, from LOD 0's triangles
/// first, then lower LODs for vertices only they use. Also sets the
/// choice's morph targets in `st.morph`.
pub fn attributes(
    ir: &ModelIr,
    at: (usize, usize),
    (lods, bones): (usize, usize),
    st: &mut State<'_>,
) -> Option<Value> {
    let base = mesh::single(ir, at, &Pick::default());
    let (mut lists, mut parts) = (Vec::new(), Vec::new());
    for lod in 0..lods {
        let pick = Pick {
            lod,
            ..Pick::default()
        };
        let scene = mesh::single_indices(ir, at, &pick);
        lists.push(scene.indices);
        parts.extend(scene.parts);
    }
    let tangents = st.mats.normal_mapped(ir, &parts, &mut st.buf);
    let lists = tangents.then_some(lists.as_slice());
    let attrs = geometry::attributes(&base, (bones, lists), &mut st.buf)?;
    let room = (&mut st.notes, &mut st.room);
    st.morph = crate::morph::build(ir, (at, parts.len()), &base, &mut st.buf, room);
    Some(attrs)
}
