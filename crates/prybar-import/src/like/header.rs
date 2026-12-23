use std::collections::HashMap;

use prybar_gltf::convention::{choice_name, Record};
use prybar_gltf::{labels, switches};
use prybar_mdl::ir::{Lod, ModelIr, SubModel};

use super::boxes;
use crate::report::{some, ImportReport};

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
    let now: HashMap<_, _> = levels(ir).into_iter().collect();
    let fewer = |(name, n): (String, usize)| now.get(&name).is_some_and(|&m| m < n).then_some(name);
    let lost: Vec<String> = levels(like).into_iter().filter_map(fewer).collect();
    // A mesh under a new name has no other to compare with.
    if !lost.is_empty() || switches(ir).len() < switches(like).len() {
        let of = if lost.is_empty() { "" } else { " of " };
        report.warn(format!(
            "LODs{of}{} are in the --like model and not in the file: they are gone. Export the \
             model with its LODs to keep them",
            some(&lost)
        ));
    }
}

/// Each body group choice, and how many LODs it draws something in.
fn levels(ir: &ModelIr) -> Vec<(String, usize)> {
    let drawn = |l: &Lod| l.meshes.iter().any(|m| !m.triangles.is_empty());
    let count = |m: &SubModel| m.lods.iter().rposition(drawn).map_or(0, |n| n + 1);
    let named = labels(ir).into_iter().zip(&ir.body_parts);
    let each = named.flat_map(|(names, part)| {
        let choices = names.choices.into_iter().zip(&part.models);
        choices.map(move |(c, m)| (choice_name(&names.name, &c, 0), count(m)))
    });
    each.collect()
}
