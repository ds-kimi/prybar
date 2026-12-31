use prybar_scene::pose::parent;

use super::{rows::rows, Hold};
use crate::bake::key::{Ask, Track};
use crate::bake::names::Space;
use crate::bake::plan::Plan;
use crate::bake::reach::Now;
use crate::Error;

/// The bones so that each comes after those it depends on: its parent or
/// holder, and the bones whose axes its keys use. The bones of a limb come
/// in one row, as those of a chain do, after what any of them and its goal need.
pub fn order(
    plan: &Plan<'_>,
    (now, limbs): (&[Option<Hold>], &[Now]),
    t: f64,
) -> Result<Vec<usize>, Error> {
    let by = |i: usize| now[i].as_ref().map_or(Space::Parent, |h| h.by);
    let needs = (0..now.len()).map(|i| needs(plan, i, by(i)));
    let mut needs: Vec<Vec<usize>> = needs.collect();
    let rows = rows(plan, limbs, &mut needs, t);
    let mut done = vec![false; now.len()];
    let mut out = Vec::with_capacity(now.len());
    while out.len() < now.len() {
        let before = out.len();
        for row in &rows {
            if !done[row[0]] && needs[row[0]].iter().all(|&n| done[n]) {
                row.iter().for_each(|&i| done[i] = true);
                out.extend(row);
            }
        }
        if out.len() == before {
            return Err(circle(plan, &needs, &done, t));
        }
    }
    Ok(out)
}

/// What bone `i` needs, held by `by`.
fn needs(plan: &Plan<'_>, i: usize, by: Space) -> Vec<usize> {
    let bone = |s: Space| match s {
        Space::Model => None,
        Space::Parent => parent(&plan.bones[i], i),
        Space::Bone(b) => Some(b),
    };
    let all = std::iter::once(by).chain(spaces(&plan.tracks[i]));
    all.filter_map(bone).collect()
}

fn spaces(track: &Track) -> impl Iterator<Item = Space> + '_ {
    let all = track.moves.iter().chain(&track.turns);
    all.filter_map(|p| match &p.ask {
        Ask::Nothing => None,
        Ask::At(_, s) => Some(*s),
        Ask::Move(_, s) | Ask::Turn(_, s) => *s,
    })
}

/// Names two bones of the circle, found by walking it until a bone comes
/// back.
fn circle(plan: &Plan<'_>, needs: &[Vec<usize>], done: &[bool], t: f64) -> Error {
    let next = |i: usize| needs[i].iter().copied().find(|&n| !done[n]).unwrap_or(i);
    let start = done.iter().position(|d| !d).unwrap_or(0);
    let on = (0..done.len()).fold(start, |i, _| next(i));
    let (a, b) = (&plan.bones[on].name, &plan.bones[next(on)].name);
    let why = format!(
        "at {t} s {a:?} depends on {b:?}, which itself depends on {a:?}. Let one of them \
         move on its own, or end a reach with \"till\" when its bone takes what it reaches for"
    );
    Error::spec("follow", why)
}
