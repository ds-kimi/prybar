use prybar_export::smd::anim_smd;
use prybar_mdl::ir::{Animation, ModelIr};
use prybar_scene::pose;

use super::left::Used;
use super::Put;
use crate::qc::refs::{Ref, What};
use crate::Import;

const LAYER: &str = "is added onto other poses by the QC (delta), and the file does not say it is \
     a layer: if it holds whole poses, the model will bend twice as far";

/// The animation `one` asks for: that of the first sequence that plays
/// it.
pub fn put(import: &Import, one: &Ref, used: &mut Used, warnings: &mut Vec<String>) -> Put {
    let What::Motion { of, layer, made } = &one.what else {
        return Put::Keep;
    };
    let ir = &import.ir;
    let real = of.iter().filter(|_| !import.made_idle);
    let found: Vec<usize> = real.filter_map(|name| find(ir, name)).collect();
    let anim = found.first().and_then(|&f| pose::animation(ir, f));
    let Some((anim, (&first, others))) = anim.zip(found.split_first()) else {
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
    if *layer && !made && pose::layer(ir, first).is_none() {
        warnings.push(format!("{}: {:?} {LAYER}", one.at, name(first)));
    }
    match made {
        true => Put::Spare(anim_smd(ir, anim)),
        false => Put::Text(anim_smd(ir, anim)),
    }
}

fn find(ir: &ModelIr, name: &str) -> Option<usize> {
    let mut all = ir.sequences.iter();
    all.position(|s| s.name.eq_ignore_ascii_case(name))
}

/// Whether two animations are one, read twice.
fn near(a: &Animation, b: &Animation) -> bool {
    let same = |x: &[f32], y: &[f32]| x.iter().zip(y).all(|(p, q)| (p - q).abs() < 1e-2);
    let mut frames = a.frames.iter().zip(&b.frames);
    a.frames.len() == b.frames.len()
        && frames.all(|(f, g)| {
            let mut poses = f.iter().zip(g);
            poses.all(|(p, q)| {
                let turned = q.quat.map(|c| -c);
                same(&p.position, &q.position) && (same(&p.quat, &q.quat) || same(&p.quat, &turned))
            })
        })
}
