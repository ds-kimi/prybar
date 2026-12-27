//! Flexes, their controllers and rules, and eyes.

mod descs;
mod eyes;
mod keep;
mod only;
mod pairs;
mod put;
mod shapes;
mod twins;

use prybar_gltf::labels;
use prybar_mdl::ir::{ModelIr, SubModel};

use super::Bones;
use crate::report::ImportReport;
use crate::{flex, Error};

/// Takes the other model's face. A shape the file did not change keeps
/// how that model stores it (stereo pairs, ramps, eyelids); the others
/// are the file's.
pub fn merge(
    ir: &mut ModelIr,
    like: &ModelIr,
    bones: &Bones,
    report: &mut ImportReport,
) -> Result<(), Error> {
    descs::merge(ir, like, report)?;
    let parts = labels(like);
    for (theirs, part) in parts.iter().zip(&like.body_parts) {
        for (choice, from) in theirs.choices.iter().zip(&part.models) {
            let at = find(ir, &theirs.name, choice).or_else(|| only::only(ir, like, from));
            let Some(at) = at else {
                only::lost((&theirs.name, choice), from, report);
                continue;
            };
            put((ir, at), like, (choice, from), bones, report);
        }
    }
    ir.flex_controllers.clone_from(&like.flex_controllers);
    ir.flex_rules.clone_from(&like.flex_rules);
    match flex::over(flex::frames(ir)) {
        Some(why) => Err(Error::Limit(why)),
        None => Ok(()),
    }
}

/// The eyes and unchanged shapes of `from`, called `choice`, for the mesh
/// at `at`.
fn put(
    (ir, at): (&mut ModelIr, (usize, usize)),
    like: &ModelIr,
    (choice, from): (&str, &SubModel),
    bones: &Bones,
    report: &mut ImportReport,
) {
    let eyes = eyes::moved(from, (ir, like), bones, report);
    let own = &mut ir.body_parts[at.0].models[at.1];
    own.eyeball_count = eyes.len() as i32;
    own.eyeballs = eyes;
    let kept = keep::unchanged(own, from);
    let mut eyes = own.eyeballs.iter();
    if eyes.any(|e| lids(from, e).any(|d| !kept.contains(&d))) {
        report.warn(format!(
            "The eyelid shapes of {choice:?} changed, or its vertices did: glTF cannot hold how \
             they close, check the eyelid lines of the QC"
        ));
    }
}

fn find(ir: &ModelIr, part: &str, choice: &str) -> Option<(usize, usize)> {
    let mut parts = ir.body_parts.iter();
    let pi = parts.position(|p| p.name.eq_ignore_ascii_case(part))?;
    let mut models = ir.body_parts[pi].models.iter();
    let mi = models.position(|m| m.name.eq_ignore_ascii_case(choice))?;
    Some((pi, mi))
}

/// The lid flexes of `eye` that `model` has shapes for.
fn lids(model: &SubModel, eye: &prybar_mdl::ir::Eyeball) -> impl Iterator<Item = i32> {
    let has = |d: &i32| {
        let mut all = model.meshes.iter().flat_map(|m| &m.flexes);
        all.any(|f| f.desc == *d)
    };
    let both = [eye.upper_lid_flex_desc, eye.lower_lid_flex_desc];
    let found: Vec<i32> = both.into_iter().filter(has).collect();
    found.into_iter()
}
