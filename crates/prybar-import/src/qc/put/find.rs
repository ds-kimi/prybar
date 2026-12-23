use prybar_mdl::ir::{BodyPart, ModelIr};

use crate::qc::path::stem;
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

/// The choice of `part` called like `file`, a stem.
pub fn called(part: &BodyPart, file: &str) -> Option<usize> {
    let mut models = part.models.iter();
    models.position(|m| !m.lods.is_empty() && mesh(&m.name) == file)
}

/// The stem of a mesh name, which ends in an extension only when it came
/// from a file: `arms.v2` is whole.
pub fn mesh(name: &str) -> String {
    let low = name.to_lowercase();
    let file = [".smd", ".dmx", ".obj"].iter().any(|e| low.ends_with(e));
    match file {
        true => stem(&low),
        false => stem(&format!("{low}.smd")),
    }
}
