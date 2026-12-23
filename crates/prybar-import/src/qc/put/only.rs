use prybar_mdl::ir::ModelIr;

use crate::qc::refs::Ref;

/// The one mesh of a file, for a QC that has one too.
pub fn only(ir: &ModelIr, refs: &[Ref]) -> Option<(usize, usize)> {
    let bodies = refs.iter().filter(|r| r.is_body());
    let mut real = Vec::new();
    for (p, part) in ir.body_parts.iter().enumerate() {
        let each = part.models.iter().enumerate();
        real.extend(
            each.filter(|(_, m)| !m.lods.is_empty())
                .map(|(m, _)| (p, m)),
        );
    }
    (bodies.count() == 1 && real.len() == 1).then(|| real[0])
}
