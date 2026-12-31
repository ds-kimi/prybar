use glam::{DQuat, DVec3};
use prybar_mdl::ir::ModelIr;

use super::times::times;
use crate::bake::local::on_parents;
use crate::bake::names::{Names, Space};
use crate::bake::reach::{Goal, Place};
use crate::bake::stored::moment;
use crate::math::{axis_angle, Rigid};
use crate::spec::{hint, Reach};
use crate::Error;

pub fn goal(
    (at, r): (&str, &Reach),
    end: usize,
    (ir, seconds): (&ModelIr, f64),
    names: &Names<'_>,
) -> Result<Goal, Error> {
    let (to, on) = carrier(at, r.to.as_deref().unwrap_or("model"), ir, names)?;
    let place = place((at, r), end, ir, (to, on))?;
    let [start, from, bent, till, back] = times((at, r), seconds)?;
    let turns = r.turn.iter().map(|t| axis_angle(t.axis.0, t.deg));
    Ok(Goal {
        at: at.into(),
        to,
        on,
        place,
        by: r.by.unwrap_or_default().into(),
        face: r.face.iter().map(|f| (f.axis.0, f.to.0)).collect(),
        turn: turns.fold(DQuat::IDENTITY, |all, one| one * all),
        point: r.point.unwrap_or_default().into(),
        through: r.through.iter().map(|&v| v.into()).collect(),
        roll: r.roll,
        ease: r.ease,
        start,
        from,
        bent,
        till,
        back,
    })
}

fn place(
    (at, r): (&str, &Reach),
    end: usize,
    ir: &ModelIr,
    (by, on): (Space, Rigid),
) -> Result<Place, Error> {
    let Some(like) = &r.like else {
        let at = r.at.map(DVec3::from_array);
        return Ok(at.map_or(Place::Here, Place::At));
    };
    if let (None, Some(t)) = (&like.sequence, like.t) {
        return Ok(Place::Then(t));
    }
    let world = on_parents(&ir.bones, &moment(ir, like, &format!("{at}.like"))?);
    let on = held(by, &world).then(on);
    Ok(Place::Like(on.sees(world[end])))
}

/// A bone or, when none has the name, an attachment and its place on one.
fn carrier(at: &str, to: &str, ir: &ModelIr, names: &Names<'_>) -> Result<(Space, Rigid), Error> {
    let at = format!("{at}.to");
    if to == "parent" {
        return Err(Error::spec(at, "is a bone, an attachment or \"model\""));
    }
    let error = match names.space(&at, to) {
        Ok(space) => return Ok((space, Rigid::IDENTITY)),
        Err(e) => e,
    };
    let known = || ir.attachments.iter().map(|a| a.name.as_str());
    let same = |n: &str| n.eq_ignore_ascii_case(to);
    let Some(i) = known().position(same) else {
        return Err(match hint(to, known()) {
            h if h.starts_with(" Did") => Error::spec(at, format!("no attachment is {to:?}.{h}")),
            _ => error,
        });
    };
    let a = &ir.attachments[i];
    let bone = usize::try_from(a.bone).ok().filter(|b| *b < ir.bones.len());
    let bone = bone.ok_or_else(|| Error::spec(at, "is an attachment without a bone"))?;
    Ok((Space::Bone(bone), Rigid::from(a.local)))
}

pub fn held(by: Space, world: &[Rigid]) -> Rigid {
    match by {
        Space::Bone(b) => world[b],
        _ => Rigid::IDENTITY,
    }
}
