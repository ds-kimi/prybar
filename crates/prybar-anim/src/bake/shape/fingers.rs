use glam::DQuat;
use prybar_mdl::ir::ModelIr;
use prybar_scene::pose::parent;

use super::{curl, Fingers};
use crate::bake::local::under_parents;
use crate::bake::stored::moment;
use crate::math::Rigid;
use crate::rig::{bones, under, Role};
use crate::spec::{Hand, Shape};
use crate::Error;

/// Degrees a joint has to bend between open and closed to call it that.
const LITTLE: f64 = 15.0;

/// The finger bones below `hand`, or all bones there when none is known
/// to be one.
pub fn fingers(at: &str, ir: &ModelIr, hand: usize) -> Result<Fingers, Error> {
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
    Ok(Fingers {
        hand,
        bones,
        points: Vec::new(),
    })
}

/// How `h` turns `bones`; `None` leaves them to the base.
pub fn turns(
    (at, h): (&str, &Hand),
    ir: &ModelIr,
    bones: &[usize],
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
    let (ends, bends) = curl::ends(ir, bones).ok_or_else(|| Error::spec(at, none))?;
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
