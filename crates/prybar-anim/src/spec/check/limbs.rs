use super::number::{name, time, vector, within};
use crate::spec::{Hand, Like, Reach, Shape, Spec};
use crate::{Error, MAX_BONES, MAX_FRAMES, MAX_NUMBER};

pub fn check(spec: &Spec) -> Result<(), Error> {
    for (i, r) in spec.reach.iter().enumerate() {
        reach(&format!("reach[{i}]"), r)?;
    }
    for (i, h) in spec.hand.iter().enumerate() {
        hand(&format!("hand[{i}]"), h)?;
    }
    Ok(())
}

fn reach(at: &str, r: &Reach) -> Result<(), Error> {
    name(&format!("{at}.bone"), &r.bone)?;
    r.ease.check(at)?;
    for (what, n) in [("root", &r.root), ("to", &r.to)] {
        n.as_ref()
            .map_or(Ok(()), |n| name(&format!("{at}.{what}"), n))?;
    }
    if r.at.is_some() && r.like.is_some() {
        let why = "\"at\" and \"like\" are both a place: give one of them";
        return Err(Error::spec(at, why));
    }
    super::lists::turns(at, &r.turn)?;
    super::face::check(at, &r.face)?;
    super::lists::way(at, r.point, &r.through)?;
    r.at.map_or(Ok(()), |v| vector(&format!("{at}.at"), v))?;
    within(&format!("{at}.roll"), r.roll, -360.0, 360.0)?;
    r.by.map_or(Ok(()), |v| vector(&format!("{at}.move"), v))?;
    r.like.as_ref().map_or(Ok(()), |l| like(at, l))?;
    for (what, t) in [("from", r.from), ("till", r.till), ("blend", r.blend)] {
        t.map_or(Ok(()), |t| time(&format!("{at}.{what}"), t))?;
    }
    let from = r.from.unwrap_or(0.0);
    match r.till {
        Some(till) if till < from => {
            let why = format!("lets go at {till} s, before it is there at {from} s");
            Err(Error::spec(at, why))
        }
        _ => Ok(()),
    }
}

fn hand(at: &str, h: &Hand) -> Result<(), Error> {
    time(&format!("{at}.t"), h.t)?;
    h.ease.check(at)?;
    name(&format!("{at}.bone"), &h.bone)?;
    let only = h.only.iter();
    only.take(MAX_BONES)
        .try_for_each(|n| name(&format!("{at}.only"), n))?;
    h.amount
        .map_or(Ok(()), |a| within(&format!("{at}.amount"), a, 0.0, 1.0))?;
    match &h.shape {
        Shape::Like(l) if l.sequence.is_none() => {
            Err(Error::spec(format!("{at}.shape"), "needs a \"sequence\""))
        }
        Shape::Like(l) => like(&format!("{at}.shape"), l),
        _ => Ok(()),
    }
}

fn like(at: &str, l: &Like) -> Result<(), Error> {
    if let Some(s) = &l.sequence {
        name(&format!("{at}.sequence"), s)?;
    }
    match (l.frame, l.t) {
        (Some(_), None) if l.sequence.is_none() => {
            let why = "is a moment of this animation without \"sequence\": give \"t\"";
            Err(Error::spec(at, why))
        }
        (Some(f), None) => within(&format!("{at}.frame"), f, 0.0, MAX_FRAMES as f64),
        (None, Some(t)) => within(&format!("{at}.t"), t, 0.0, MAX_NUMBER),
        _ => Err(Error::spec(at, "needs \"frame\" or \"t\" (seconds)")),
    }
}
