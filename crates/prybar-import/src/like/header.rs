use prybar_gltf::convention::Record;
use prybar_gltf::{labels, switches};
use prybar_mdl::ir::ModelIr;

use super::boxes;
use crate::report::ImportReport;

/// Model-wide settings. `$modelname` stays the file's, and so do the
/// material folders an export recorded.
pub fn merge(ir: &mut ModelIr, like: &ModelIr, record: Option<&Record>) {
    ir.surface_prop.clone_from(&like.surface_prop);
    ir.key_values.clone_from(&like.key_values);
    ir.mass = like.mass;
    (ir.eye_position, ir.illum_position) = (like.eye_position, like.illum_position);
    let grown = boxes::grown(ir, like);
    (ir.hull_min, ir.hull_max) = grown((like.hull_min, like.hull_max));
    (ir.view_min, ir.view_max) = grown((like.view_min, like.view_max));
    ir.phoneme_filter = like.phoneme_filter;
    ir.pose_params.clone_from(&like.pose_params);
    if record.is_none() {
        ir.material_dirs.clone_from(&like.material_dirs);
    }
    let same = |a: &str, b: &str| {
        a.replace('\\', "/")
            .eq_ignore_ascii_case(&b.replace('\\', "/"))
    };
    for include in &like.include_models {
        if !ir
            .include_models
            .iter()
            .any(|i| same(&i.path, &include.path))
        {
            ir.include_models.push(include.clone());
        }
    }
}

/// What an export of `like` would have recorded of its body groups and
/// LODs, for a file that lost it.
pub fn layout(like: &ModelIr) -> Record {
    Record {
        body_parts: labels(like),
        lods: switches(like),
        ..Record::default()
    }
}

/// Tells of LODs that `like` has and the file does not: an export leaves
/// them out unless asked, and nothing else would say they are gone.
pub fn lods(ir: &ModelIr, like: &ModelIr, report: &mut ImportReport) {
    let (now, before) = (switches(ir).len(), switches(like).len());
    if now < before {
        report.warn(format!(
            "The --like model has {before} LODs and the file {now}: the others are gone. Export \
             the model with its LODs to keep them"
        ));
    }
}
