use glam::DVec3;

use super::names::{Names, Space};
use crate::spec::{Ease, End, Key};
use crate::{Error, Spec};

/// What a key asks for, once its bones are found. `None` as a space is
/// the bone itself.
#[derive(Debug, Clone, PartialEq)]
pub enum Ask {
    /// The pose without keys.
    Nothing,
    Move(DVec3, Option<Space>),
    At(DVec3, Space),
    Turn(Vec<(DVec3, f64)>, Option<Space>),
}

#[derive(Debug, Clone)]
pub struct Point {
    pub t: f64,
    pub ease: Ease,
    pub ask: Ask,
}

/// The keys of one bone in order of time. Moves and turns go their own
/// ways, so a key that only turns does not stop a move.
#[derive(Debug, Clone, Default)]
pub struct Track {
    pub moves: Vec<Point>,
    pub turns: Vec<Point>,
}

/// One track per bone.
pub fn tracks(spec: &Spec, names: &Names<'_>, seconds: f64) -> Result<Vec<Track>, Error> {
    let mut out = vec![Track::default(); names.bones.len()];
    for (i, k) in spec.keys.iter().enumerate() {
        let at = format!("keys[{i}]");
        let bone = names.bone(&format!("{at}.bone"), &k.bone)?;
        let t = super::plan::inside(&format!("{at}.t"), k.t, seconds)?;
        let space = k.space.as_deref();
        let space = space.map(|s| space_of((&at, s), names, bone)).transpose()?;
        let (moves, turns) = asks(k, space);
        let own = &mut out[bone];
        for (ask, list) in [(moves, &mut own.moves), (turns, &mut own.turns)] {
            let Some(ask) = ask else { continue };
            if list.iter().any(|p: &Point| p.t == t) {
                let why = format!("{:?} already has a key of this kind at {} s", k.bone, k.t);
                return Err(Error::spec(at, why));
            }
            list.push(Point {
                t,
                ease: k.ease,
                ask,
            });
        }
    }
    let lists = out.iter_mut().flat_map(|t| [&mut t.moves, &mut t.turns]);
    lists.for_each(|l| close(l, spec, seconds));
    Ok(out)
}

fn space_of((at, name): (&str, &str), names: &Names<'_>, bone: usize) -> Result<Space, Error> {
    let at = format!("{at}.in");
    let space = names.space(&at, name)?;
    if space == Space::Bone(bone) {
        let why = "is the bone itself: leave \"in\" out for its own axes";
        return Err(Error::spec(at, why));
    }
    Ok(space)
}

fn asks(k: &Key, space: Option<Space>) -> (Option<Ask>, Option<Ask>) {
    let by = k.by.map(|v| Ask::Move(DVec3::from_array(v), space));
    let at =
        k.at.map(|v| Ask::At(DVec3::from_array(v), space.unwrap_or(Space::Model)));
    let turns = k
        .turn
        .iter()
        .map(|t| (t.axis.0.normalize(), t.deg))
        .collect();
    let turn = (!k.turn.is_empty()).then_some(Ask::Turn(turns, space));
    (by.or(at), turn)
}

/// Adds the ends nobody wrote: from the base pose, and back to it or to
/// the start when the spec says so.
fn close(list: &mut Vec<Point>, spec: &Spec, seconds: f64) {
    list.sort_by(|a, b| a.t.total_cmp(&b.t));
    let point = |t, ask| Point {
        t,
        ease: Ease::InOut,
        ask,
    };
    let Some(first) = list.first() else { return };
    if first.t > 0.0 {
        list.insert(0, point(0.0, Ask::Nothing));
    }
    let open = list.last().is_some_and(|p| p.t < seconds);
    if open && spec.end == End::Base {
        list.push(point(seconds, Ask::Nothing));
    } else if open && spec.looping {
        list.push(point(seconds, list[0].ask.clone()));
    }
}
