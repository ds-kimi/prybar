use prybar_mdl::ir::ModelIr;

use crate::flex::matched;
use crate::limits::{self, MAX_FLEXES};
use crate::report::ImportReport;
use crate::Error;

/// Numbers the flexes as the other model does, so that its rules hold;
/// new ones follow. Of names alike the same one matches.
pub fn merge(ir: &mut ModelIr, like: &ModelIr, report: &mut ImportReport) -> Result<(), Error> {
    let mut names = like.flex_descs.clone();
    let found = matched(&ir.flex_descs, &names);
    let mut number = |(name, at): (&String, Option<usize>)| {
        let at = at.unwrap_or_else(|| {
            names.push(name.clone());
            names.len() - 1
        });
        at as i32
    };
    let new: Vec<i32> = ir.flex_descs.iter().zip(found).map(&mut number).collect();
    let models = ir.body_parts.iter_mut().flat_map(|p| &mut p.models);
    for flex in models
        .flat_map(|m| &mut m.meshes)
        .flat_map(|m| &mut m.flexes)
    {
        // The import numbered them itself, so each is there.
        flex.desc = new[flex.desc as usize];
    }
    ir.flex_descs = names;
    let count = ("flexes", ir.flex_descs.len(), MAX_FLEXES);
    limits::check(report, count, "Remove unused shape keys.")
}
