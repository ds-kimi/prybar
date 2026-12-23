use prybar_mdl::ir::{ModelIr, SubModel};

use crate::flex::flexed;
use crate::report::ImportReport;

/// Where `from`, the one choice of `like` with a face, is in a file that
/// calls it something else: its only one with shape keys.
pub fn only(ir: &ModelIr, like: &ModelIr, from: &SubModel) -> Option<(usize, usize)> {
    let all = |m: &ModelIr| -> Vec<(usize, usize)> {
        let parts = m.body_parts.iter().enumerate();
        let each = parts.flat_map(|(p, part)| {
            let models = part.models.iter().enumerate();
            let models = models.filter(|(_, m)| flexed(m));
            models.map(move |(i, _)| (p, i))
        });
        each.collect()
    };
    match (&all(ir)[..], &all(like)[..]) {
        ([at], [_]) if flexed(from) => Some(*at),
        _ => None,
    }
}

/// Says that the face of `from` found no mesh.
pub fn lost((part, choice): (&str, &str), from: &SubModel, report: &mut ImportReport) {
    if flexed(from) || !from.eyeballs.is_empty() {
        report.warn(format!(
            "The eyes and shapes of {part:?} were left out: the file has no mesh named \
             \"{part}/{choice}\""
        ));
    }
}
