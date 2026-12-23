use std::collections::HashMap;

use prybar_export::qc::ident;
use prybar_mdl::ir::ModelIr;

use crate::limits::{self, MAX_FLEXES};
use crate::report::ImportReport;
use crate::Error;

/// Numbers the flexes as the other model does, so that its rules hold;
/// new ones follow. Names are compared as the QC spells them.
pub fn merge(ir: &mut ModelIr, like: &ModelIr, report: &mut ImportReport) -> Result<(), Error> {
    let key = |name: &String| ident(name).to_lowercase();
    let mut names = like.flex_descs.clone();
    let mut known: HashMap<String, i32> = HashMap::new();
    for (name, i) in names.iter().zip(0..) {
        known.entry(key(name)).or_insert(i);
    }
    let mut number = |name: &String| {
        *known.entry(key(name)).or_insert_with(|| {
            names.push(name.clone());
            names.len() as i32 - 1
        })
    };
    let new: Vec<i32> = ir.flex_descs.iter().map(&mut number).collect();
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
