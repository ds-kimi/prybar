use prybar_mdl::ir::ModelIr;
use prybar_scene::mesh::{self, Pick};
use serde_json::{json, Value};

use super::{conversion, State};
use crate::geometry;
use crate::skeleton::Skeleton;
use crate::{Options, Units};

/// The nodes of one body group choice: LOD 0, then the other LODs when
/// asked. A choice without vertices (a "blank" choice) still gets an
/// empty node so the body group lists every option.
pub fn nodes(
    ir: &ModelIr,
    at: (usize, usize),
    opts: &Options,
    skel: Option<&Skeleton>,
    st: &mut State<'_>,
) -> Vec<usize> {
    let lods = ir.body_parts[at.0].models[at.1].lods.len().max(1);
    let lods = if opts.lods { lods } else { 1 };
    let mut out = Vec::new();
    for lod in 0..lods {
        if st.buf.full() {
            if !std::mem::replace(&mut st.skipped, true) {
                st.notes.push(format!(
                    "Skipped body part {} choice {} LOD {lod} and everything after: the export passed {} MiB",
                    at.0,
                    at.1,
                    crate::buffer::MAX_BIN >> 20
                ));
            }
            break;
        }
        let bones = skel.map_or(0, |s| s.bones.len());
        let prims = primitives(ir, (at, lod), (lods, bones), st);
        let node = node(ir, at, lod, opts.units, skel.is_some());
        out.push(push(node, prims, skel.is_some(), st));
    }
    out
}

/// LOD `lod`'s primitives over the choice's shared vertex accessors
/// (`st.attrs`, with `bones` joints, over the `lods` exported LODs). They are written by the first LOD
/// that has triangles, so a choice without any adds no unused data, and
/// later LODs only add their own indices.
fn primitives(
    ir: &ModelIr,
    (at, lod): ((usize, usize), usize),
    (lods, bones): (usize, usize),
    st: &mut State<'_>,
) -> Vec<Value> {
    if lod == 0 {
        st.attrs = None;
        st.morph = None;
    }
    let scene = mesh::single_indices(
        ir,
        at,
        &Pick {
            lod,
            ..Pick::default()
        },
    );
    if scene.parts.is_empty() {
        return Vec::new();
    }
    if st.attrs.is_none() {
        st.attrs = super::shared::attributes(ir, at, (lods, bones), st);
    }
    let Some(attrs) = &st.attrs else {
        return Vec::new();
    };
    geometry::primitives(ir, &scene, attrs, &mut st.mats, &mut st.buf)
}

/// Pushes the node, with its mesh when it has primitives.
fn push(mut node: Value, prims: Vec<Value>, skinned: bool, st: &mut State) -> usize {
    if !prims.is_empty() {
        let mut mesh = json!({ "name": node["name"], "primitives": prims });
        if let Some(m) = &st.morph {
            if !crate::morph::attach(&mut mesh, m, &mut st.refs) {
                st.notes.push(
                    "Morph targets left out of some meshes: the export would get too large".into(),
                );
            }
        }
        st.meshes.push(mesh);
        node["mesh"] = (st.meshes.len() - 1).into();
        if skinned {
            node["skin"] = 0.into();
        }
    }
    st.nodes.push(node);
    st.nodes.len() - 1
}

/// `<body part>/<choice>[/lodN]`. Without a skeleton the node carries
/// the unit conversion itself; with one the armature does.
fn node(ir: &ModelIr, (pi, mi): (usize, usize), lod: usize, units: Units, skinned: bool) -> Value {
    let part = &ir.body_parts[pi];
    let label = |s: &str, i: usize| {
        if s.is_empty() {
            i.to_string()
        } else {
            s.to_string()
        }
    };
    let (group, choice) = (label(&part.name, pi), label(&part.models[mi].name, mi));
    let mut name = format!("{group}/{choice}");
    if lod > 0 {
        name.push_str(&format!("/lod{lod}"));
    }
    let extras =
        json!({ "bodygroup": group, "choice": mi, "visible": mi == 0 && lod == 0, "lod": lod });
    let node = json!({ "name": name, "extras": extras });
    if skinned {
        node
    } else {
        conversion(units, node)
    }
}
