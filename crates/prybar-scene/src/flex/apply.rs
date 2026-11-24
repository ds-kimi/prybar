use glam::Vec3;
use prybar_mdl::ir::{Flex, Mesh, ModelIr, VertexDelta};

use super::weight;
use crate::mesh::{Scene, Span, STRIDE};

/// Writes the vertices of `bind` with every flex's deltas added, scaled
/// by its weight, into `out`. `weights[d]` is the value of flex desc `d`
/// (as flex rules produce them); missing descs weigh 0. Starting from
/// `bind` each time keeps repeated calls from stacking; skin `out`
/// afterwards with [`crate::pose::skin_vertices`], as the engine flexes
/// before skinning. Bind values are copied as stored, and bounds stay
/// those of the bind pose.
pub fn apply(bind: &Scene, ir: &ModelIr, weights: &[f32], out: &mut Vec<f32>) {
    out.clear();
    out.extend_from_slice(&bind.vertices);
    for &span in &bind.spans {
        let model = ir
            .body_parts
            .get(span.part)
            .and_then(|p| p.models.get(span.model));
        for mesh in model.map_or(&[][..], |m| &m.meshes) {
            for flex in &mesh.flexes {
                add_flex(out, span, mesh, flex, weights);
            }
        }
    }
}

/// Deltas index vertices relative to their mesh; anything outside the
/// mesh (or its sub-model's span) is skipped so a hostile file cannot
/// move vertices the flex does not own.
fn add_flex(vertices: &mut [f32], span: Span, mesh: &Mesh, flex: &Flex, weights: &[f32]) {
    let offset = usize::try_from(mesh.vertex_offset).unwrap_or(usize::MAX);
    let owned = usize::try_from(mesh.vertex_count).unwrap_or(0);
    for d in &flex.deltas {
        let w = weight(weights, flex, d.side);
        let index = offset.saturating_add(usize::from(d.index));
        if w == 0.0 || usize::from(d.index) >= owned || index >= span.count as usize {
            continue;
        }
        let at = (span.base as usize + index) * STRIDE;
        if let Some(v) = vertices.get_mut(at..at + STRIDE) {
            add(v, d, w);
        }
    }
}

/// All six values or none, so a broken delta cannot half-move a vertex.
/// The normal is kept unit length for consumers that light it unposed;
/// one that cancels out keeps the old normal.
fn add(v: &mut [f32], d: &VertexDelta, w: f32) {
    let p = [0, 1, 2].map(|a| v[a] + d.position[a] * w);
    let n = Vec3::from_array([0, 1, 2].map(|a| v[3 + a] + d.normal[a] * w));
    if p.iter().all(|c| c.is_finite()) && n.is_finite() {
        v[0..3].copy_from_slice(&p);
        if let Some(n) = n.try_normalize() {
            v[3..6].copy_from_slice(&n.to_array());
        }
    }
}
