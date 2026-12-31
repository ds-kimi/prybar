use super::{found, Check, Finding};
use crate::known::{loose, Loose};
use crate::math::Rigid;
use crate::rig::Role;
use crate::{Clip, Known};

/// Half the picture of a view model to the sides and up, as slopes, with
/// room for a wide screen.
const SIDES: f64 = 0.85;
const UP: f64 = 0.6;
/// Seconds at the end after which it is no longer about to come back.
const LONG: f64 = 0.3;

/// Arms without legs and head are a view model; many keep the hips. The eye is at 0,0,0 and looks
/// along -Y, as the sequences are shown here.
fn seen(at: &Rigid) -> bool {
    let depth = -at.pos.y;
    depth > 0.0 && at.pos.x.abs() < depth * SIDES && at.pos.z.abs() < depth * UP
}

/// What the hands hold is in the picture first and not at the end. One that
/// is put away does that on purpose.
pub fn out(k: &Known, clip: &Clip, _: Option<usize>) -> Vec<Finding> {
    let body = [Role::Foot, Role::Thigh, Role::Head];
    if body.into_iter().any(|r| !k.with_role(r).is_empty()) || k.with_role(Role::Hand).is_empty() {
        return Vec::new();
    }
    let one = |l: Loose| {
        let path = clip.seen(l.head, None);
        let back = path.iter().rposition(seen)?;
        let gone = (path.len() - 1 - back) as f64 / clip.fps;
        let hint = "leaves the picture of the player and does not come back";
        let at = (l.head, back + 1);
        (seen(&path[0]) && gone > LONG)
            .then(|| found((k, clip), Check::OutOfView, at, (gone, "seconds"), hint))
    };
    loose(k).into_iter().filter_map(one).collect()
}
