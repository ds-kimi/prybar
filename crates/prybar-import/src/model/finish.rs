use prybar_export::qc::ident;
use prybar_gltf::convention::Names;
use prybar_mdl::ir::{FlexController, FlexOp, FlexRule, ModelIr};

use crate::flex::flexed;
use crate::limits::MAX_CONTROLLERS;
use crate::report::ImportReport;

const LOST: &str =
    "has several choices, and Source gives shape keys only to a body part with one: \
     they are lost";

/// A slider from 0 to 1 for every flex past the first `known` that
/// nothing drives yet. Those of an existing model are as it wants them:
/// the engine moves eyelids without a rule.
pub fn finish(ir: &mut ModelIr, known: usize, report: &mut ImportReport) {
    let mut idle = undriven(ir, known);
    let room = MAX_CONTROLLERS.saturating_sub(ir.flex_controllers.len());
    if idle.len() > room {
        let left = idle.len() - room;
        report.warn(format!(
            "Source allows {MAX_CONTROLLERS} flex controllers: {left} shape keys got none and \
             need rules of their own"
        ));
        idle.truncate(room);
    }
    let mut names = Names::default();
    let known = ir.flex_controllers.iter();
    known.for_each(|c| names.reserve(&ident(&c.name)));
    idle.into_iter()
        .for_each(|flex| slide(ir, flex, &mut names));
    let several = ir.body_parts.iter().filter(|p| p.models.len() > 1);
    for part in several.filter(|p| p.models.iter().any(flexed)) {
        report.warn(format!("Body group {:?} {LOST}", part.name));
    }
}

/// Gives `flex` a slider and the rule that follows it.
fn slide(ir: &mut ModelIr, flex: i32, names: &mut Names) {
    let at = ir.flex_controllers.len() as i32;
    let name = usize::try_from(flex).ok();
    let name = name.and_then(|d| ir.flex_descs.get(d));
    ir.flex_controllers.push(FlexController {
        kind: "default".into(),
        name: names.unique(name.map_or("", |n| n), "shape"),
        min: 0.0,
        max: 1.0,
    });
    let ops = vec![FlexOp::Fetch(at)];
    ir.flex_rules.push(FlexRule { flex, ops });
}

/// The flexes past the first `known` that move something and have no rule.
fn undriven(ir: &ModelIr, known: usize) -> Vec<i32> {
    let models = ir.body_parts.iter().flat_map(|p| &p.models);
    let flexes = models.flat_map(|m| &m.meshes).flat_map(|m| &m.flexes);
    let stereo = |f: &prybar_mdl::ir::Flex| Some(f.partner).filter(|p| *p > 0);
    let mut out: Vec<i32> = flexes
        .flat_map(|f| [Some(f.desc), stereo(f)])
        .flatten()
        .collect();
    out.sort_unstable();
    out.dedup();
    out.retain(|d| usize::try_from(*d).is_ok_and(|d| d >= known));
    out.retain(|d| ir.flex_rules.iter().all(|r| r.flex != *d));
    out
}
