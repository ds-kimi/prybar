use prybar_export::smd::anim_smd;
use prybar_mdl::ir::ModelIr;
use prybar_scene::pose;

use super::left::Used;
use super::same::near;
use super::Put;
use crate::qc::refs::{Ref, What};
use crate::Import;

const LAYER: &str = "is added onto other poses by the QC (delta), and the file does not say it is \
     a layer: if it holds whole poses, the model will bend twice as far";

/// The animation `one` asks for: that of the first sequence that plays
/// it.
pub fn put(import: &Import, one: &Ref, used: &mut Used, warnings: &mut Vec<String>) -> Put {
    let What::Motion { of, layer } = &one.what else {
        return Put::Keep;
    };
    let ir = &import.ir;
    let found = of.iter().filter_map(|name| find(ir, name));
    let found: Vec<usize> = found.filter(|_| !import.made_idle).collect();
    let Some((&first, others)) = found.split_first() else {
        return Put::Keep;
    };
    let Some(anim) = pose::animation(ir, first) else {
        return Put::Keep;
    };
    used.sequences.extend(&found);
    let name = |i: usize| ir.sequences[i].name.as_str();
    let differs = |i: &&usize| pose::animation(ir, **i).is_some_and(|a| !near(a, anim));
    if let Some(&other) = others.iter().find(differs) {
        let (first, other) = (name(first), name(other));
        warnings.push(format!(
            "{}: {:?} is played by {first:?} and {other:?}, which differ in the file; {first:?} \
             was used",
            one.at, one.said
        ));
    }
    if *layer && pose::layer(ir, first).is_none() {
        warnings.push(format!("{}: {:?} {LAYER}", one.at, name(first)));
    }
    Put::Text(anim_smd(ir, anim))
}

fn find(ir: &ModelIr, name: &str) -> Option<usize> {
    let mut all = ir.sequences.iter();
    all.position(|s| s.name.eq_ignore_ascii_case(name))
}
