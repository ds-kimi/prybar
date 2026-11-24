use prybar_mdl::ir::{Flex, Mesh, ModelIr, VertexDelta};

use crate::mesh::{Scene, Span, STRIDE};

/// Adds every flex's vertex deltas to the vertices of `scene`, scaled by
/// its weight. `weights[d]` is the weight of flex desc `d` (0 to 1, as
/// flex rules produce them); missing descs weigh 0. Run it on bind
/// vertices before skinning, as the engine does.
pub fn apply(scene: &mut Scene, ir: &ModelIr, weights: &[f32]) {
    let Scene {
        vertices, spans, ..
    } = scene;
    for &span in spans.iter() {
        let model = ir
            .body_parts
            .get(span.part)
            .and_then(|p| p.models.get(span.model));
        for mesh in model.map_or(&[][..], |m| &m.meshes) {
            for flex in &mesh.flexes {
                add_flex(vertices, span, mesh, flex, weights);
            }
        }
    }
}

/// Weight of one flex for a vertex on `side` (0 = left, 255 = right). A
/// stereo flex blends its left and right desc weights; a mono one (no
/// partner) uses its own.
pub fn weight(weights: &[f32], flex: &Flex, side: u8) -> f32 {
    let at = |d: i32| {
        let w = usize::try_from(d)
            .ok()
            .and_then(|d| weights.get(d))
            .copied();
        w.filter(|w| w.is_finite()).unwrap_or(0.0)
    };
    if flex.partner <= 0 {
        return at(flex.desc);
    }
    let s = f32::from(side) / 255.0;
    at(flex.desc) * (1.0 - s) + at(flex.partner) * s
}

/// Deltas index vertices relative to their mesh; anything outside the
/// sub-model's span is skipped so a hostile file cannot reach a neighbor.
fn add_flex(vertices: &mut [f32], span: Span, mesh: &Mesh, flex: &Flex, weights: &[f32]) {
    let offset = usize::try_from(mesh.vertex_offset).unwrap_or(usize::MAX);
    for d in &flex.deltas {
        let w = weight(weights, flex, d.side);
        let index = offset.saturating_add(usize::from(d.index));
        if w == 0.0 || index >= span.count as usize {
            continue;
        }
        let at = (span.base as usize + index) * STRIDE;
        if let Some(v) = vertices.get_mut(at..at + STRIDE) {
            add(v, d, w);
        }
    }
}

fn add(v: &mut [f32], d: &VertexDelta, w: f32) {
    for a in 0..3 {
        let (p, n) = (v[a] + d.position[a] * w, v[3 + a] + d.normal[a] * w);
        if p.is_finite() && n.is_finite() {
            (v[a], v[3 + a]) = (p, n);
        }
    }
}
