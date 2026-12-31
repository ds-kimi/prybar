use glam::DQuat;
use prybar_mdl::ir::ModelIr;
use prybar_scene::pose::parent;

use super::curl;
use crate::bake::local::under_parents;
use crate::bake::names::Names;
use crate::bake::stored::moment;
use crate::math::Rigid;
use crate::rig::{bones, under, Role};
use crate::spec::{Hand, Shape};
use crate::Error;

/// Degrees a joint has to bend between open and closed to call it that.
const LITTLE: f64 = 15.0;

/// The finger bones `h` is for: those below its hand, or all bones there
/// when none is known to be one. Then all bones of the fingers these are
/// part of: how bent one is, is seen on the whole of it.
pub fn fingers(
    (at, h): (&str, &Hand),
    ir: &ModelIr,
    names: &Names<'_>,
) -> Result<(Vec<usize>, Vec<usize>), Error> {
    let hand = names.bone(&format!("{at}.bone"), &h.bone)?;
    let parents = ir.bones.iter().enumerate().map(|(i, b)| parent(b, i));
    let parents: Vec<Option<usize>> = parents.collect();
    let info = bones::all(ir, &parents, None);
    let below = |i: &usize| under(*i, hand, &parents);
    let mut bones: Vec<usize> = (0..parents.len()).filter(below).collect();
    let finger = |i: &usize| info[*i].role == Some(Role::Finger);
    if bones.iter().any(finger) {
        bones.retain(finger);
    }
    if bones.is_empty() {
        let why = format!("nothing is below {:?} to shape", ir.bones[hand].name);
        return Err(Error::spec(at, why));
    }
    if h.only.is_empty() {
        return Ok((bones.clone(), bones));
    }
    let tops = only((at, h), &bones, names)?;
    let below = |b: usize| tops.iter().any(|&t| b == t || under(b, t, &parents));
    let above = |b: usize| tops.iter().any(|&t| under(t, b, &parents));
    let row = bones.iter().copied().filter(|&b| below(b) || above(b));
    let row = row.collect();
    bones.retain(|&b| below(b));
    Ok((bones, row))
}

/// The fingers `h` names, each one of `bones`.
fn only((at, h): (&str, &Hand), bones: &[usize], names: &Names<'_>) -> Result<Vec<usize>, Error> {
    let at = format!("{at}.only");
    let one = |n: &String| {
        let known = Some(names.bone(&at, n)?).filter(|i| bones.contains(i));
        known.ok_or_else(|| Error::spec(&*at, format!("{n:?} is no finger of {:?}", h.bone)))
    };
    h.only.iter().map(one).collect()
}

/// How `h` turns `bones`, part of the fingers `row`; `None` leaves them to the base.
pub fn turns(
    (at, h): (&str, &Hand),
    ir: &ModelIr,
    (bones, row): (&[usize], &[usize]),
    warnings: &mut Vec<String>,
) -> Result<Option<Vec<DQuat>>, Error> {
    let of = |pose: &[Rigid]| Some(bones.iter().map(|&b| pose[b].rot).collect());
    let which = match &h.shape {
        Shape::Base => return Ok(None),
        Shape::Like(l) => return Ok(of(&moment(ir, l, &format!("{at}.shape"))?)),
        Shape::Open => 0,
        Shape::Fist => 1,
    };
    let none = "needs a model with sequences to take the fingers from";
    let (ends, bends) = curl::ends(ir, row).ok_or_else(|| Error::spec(at, none))?;
    if bends < LITTLE {
        let word = ["open", "fist"][which];
        let why = format!(
            "{at}: the fingers of {:?} hardly move in the model's own sequences ({bends:.0} \
             degrees a joint), so {word:?} is little more than how they always are. Turn them \
             with \"keys\"",
            h.bone
        );
        warnings.push(why);
    }
    Ok(of(&under_parents(&ir.bones, &ends[which])))
}
