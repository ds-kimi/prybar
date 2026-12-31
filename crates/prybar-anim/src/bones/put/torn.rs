use prybar_mdl::ir::ModelIr;

use crate::bones::mesh::{drawn, At};
use crate::bones::NewBone;

/// Tells of triangles with a corner on both sides of the cut.
pub fn torn(ir: &ModelIr, (at, b): (&str, &NewBone), vertices: &[At], warnings: &mut Vec<String>) {
    let mut count = 0;
    for (p, part) in ir.body_parts.iter().enumerate() {
        for (m, model) in part.models.iter().enumerate() {
            let mut has = vec![false; model.vertices.len()];
            let own = vertices.iter().filter(|v| v[..2] == [p, m]);
            own.for_each(|v| has[v[2]] = true);
            let cut = |t: &[usize; 3]| t.iter().any(|&i| has[i] != has[t[0]]);
            count += drawn(model, 0).filter(cut).count();
        }
    }
    if count > 0 {
        warnings.push(format!(
            "{at} ({}): {count} triangles hang on both what it takes and what it leaves, they \
             stretch when it moves. Take whole pieces, or move the box",
            b.name
        ));
    }
}
