use prybar_mdl::ir::ModelIr;
use prybar_scene::mesh::{self, Pick, Scene};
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
    st: &mut State,
) -> Vec<usize> {
    let lods = ir.body_parts[at.0].models[at.1].lods.len().max(1);
    let lods = if opts.lods { lods } else { 1 };
    let bones = skel.map_or(0, |s| s.bones.len());
    let pick = |lod| Pick {
        lod,
        ..Pick::default()
    };
    let base = mesh::single(ir, at, &pick(0));
    let attrs = geometry::attributes(&base, bones, &mut st.buf);
    let mut out = Vec::new();
    for lod in 0..lods {
        let prims = match &attrs {
            Some(a) => primitives(ir, (at, lod), (&base, a), st),
            None => Vec::new(),
        };
        let node = node(ir, at, lod, opts.units, skel.is_some());
        out.push(push(node, prims, skel.is_some(), st));
    }
    out
}

/// LOD `lod`'s primitives over the shared vertex accessors `attrs`;
/// `base` is LOD 0, reused rather than rebuilt.
fn primitives(
    ir: &ModelIr,
    (at, lod): ((usize, usize), usize),
    (base, attrs): (&Scene, &Value),
    st: &mut State,
) -> Vec<Value> {
    let other;
    let scene = if lod == 0 {
        base
    } else {
        other = mesh::single_indices(
            ir,
            at,
            &Pick {
                lod,
                ..Pick::default()
            },
        );
        &other
    };
    geometry::primitives(ir, scene, attrs, &mut st.mats, &mut st.buf)
}

/// Pushes the node, with its mesh when it has primitives.
fn push(mut node: Value, prims: Vec<Value>, skinned: bool, st: &mut State) -> usize {
    if !prims.is_empty() {
        st.meshes
            .push(json!({ "name": node["name"], "primitives": prims }));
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
