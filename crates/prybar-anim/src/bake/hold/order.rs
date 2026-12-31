use prybar_scene::pose::parent;

use super::Hold;
use crate::bake::names::Space;
use crate::bake::plan::Plan;
use crate::bake::track::{Ask, Track};
use crate::Error;

/// The bones so that each comes after those it depends on: its parent or
/// holder, and the bones whose axes its keys use.
pub fn order(plan: &Plan<'_>, now: &[Option<Hold>], t: f64) -> Result<Vec<usize>, Error> {
    let bone = |i: usize, s: Space| match s {
        Space::Model => None,
        Space::Parent => parent(&plan.bones[i], i),
        Space::Bone(b) => Some(b),
    };
    let needs = |i: usize| -> Vec<usize> {
        let by = now[i].as_ref().map_or(Space::Parent, |h| h.by);
        let all = std::iter::once(by).chain(spaces(&plan.tracks[i]));
        all.filter_map(|s| bone(i, s)).collect()
    };
    let needs: Vec<Vec<usize>> = (0..now.len()).map(needs).collect();
    let mut done = vec![false; now.len()];
    let mut out = Vec::with_capacity(now.len());
    while out.len() < now.len() {
        let before = out.len();
        for i in 0..now.len() {
            if !done[i] && needs[i].iter().all(|&n| done[n]) {
                done[i] = true;
                out.push(i);
            }
        }
        if out.len() == before {
            return Err(circle(plan, &needs, &done, t));
        }
    }
    Ok(out)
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
         move on its own"
    );
    Error::spec("follow", why)
}
