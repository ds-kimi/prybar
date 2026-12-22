use prybar_export::smd::{indexed_piece, placed_solids};
use prybar_mdl::ir::ModelIr;
use serde_json::json;

use super::{conversion, State};
use crate::convention::COLLISION;
use crate::geometry::unit;
use crate::Options;

/// The vertices of every piece, one run each: pieces that touch must not
/// share any, or they come back as one.
#[derive(Default)]
struct Hulls {
    points: Vec<f32>,
    normals: Vec<f32>,
    joints: Vec<[u8; 4]>,
    corners: Vec<u32>,
}

/// The node of the collision mesh, skinned to the bone of each solid when
/// the model has a skeleton. `None` unless asked for and there is one.
pub fn node(ir: &ModelIr, opts: &Options, skinned: bool, st: &mut State<'_>) -> Option<usize> {
    if !opts.physics {
        return None;
    }
    let hulls = hulls(ir);
    if hulls.corners.is_empty() {
        st.notes.push("No collision model to export".into());
        return None;
    }
    let mut attributes = json!({
        "POSITION": st.buf.floats(&hulls.points, (3, "VEC3"), true),
        "NORMAL": st.buf.floats(&hulls.normals, (3, "VEC3"), false),
    });
    let mut node = json!({ "name": COLLISION, "mesh": st.meshes.len() });
    if skinned {
        let whole = [1.0, 0.0, 0.0, 0.0].repeat(hulls.joints.len());
        attributes["JOINTS_0"] = st.buf.joints(&hulls.joints).into();
        attributes["WEIGHTS_0"] = st.buf.floats(&whole, (4, "VEC4"), false).into();
        node["skin"] = 0.into();
    } else {
        node = conversion(opts.units, node);
    }
    let indices = st.buf.indices(&hulls.corners);
    let prim = json!({ "attributes": attributes, "indices": indices });
    st.meshes
        .push(json!({ "name": COLLISION, "primitives": [prim] }));
    st.nodes.push(node);
    Some(st.nodes.len() - 1)
}

fn hulls(ir: &ModelIr) -> Hulls {
    let mut out = Hulls::default();
    for solid in placed_solids(ir) {
        let bone = u8::try_from(solid.bone).unwrap_or(0);
        for piece in &solid.pieces {
            let whole = piece.iter().flatten().flatten().all(|c| c.is_finite());
            let base = u32::try_from(out.joints.len()).ok();
            let Some(base) = base.filter(|_| whole) else {
                continue;
            };
            let piece = indexed_piece(piece);
            out.points.extend(piece.points.as_flattened());
            let normals = piece.normals.iter().flat_map(|n| unit(n));
            out.normals.extend(normals);
            out.joints
                .extend(piece.points.iter().map(|_| [bone, 0, 0, 0]));
            let corners = piece.triangles.as_flattened().iter();
            out.corners.extend(corners.map(|i| base + i));
        }
    }
    out
}

/// `$mass` of the collision model.
pub fn mass(ir: &ModelIr) -> Option<f32> {
    let blocks = &ir.physics.as_ref()?.blocks;
    let edit = blocks.iter().find(|b| b.name == "editparams")?;
    let mass: f32 = edit.get("totalmass")?.trim().parse().ok()?;
    Some(mass).filter(|m| m.is_finite() && *m > 0.0)
}
