// limits: allow fns -- the two lists and the parts they share with a reach
use super::number::{name, time, vector, within};
use crate::spec::{Follow, Key, Spec, Turn};
use crate::{Error, MAX_BONES, MAX_NUMBER, MAX_THROUGH};

pub fn check(spec: &Spec) -> Result<(), Error> {
    for (i, k) in spec.keys.iter().enumerate() {
        key(&format!("keys[{i}]"), k)?;
    }
    for (i, f) in spec.follow.iter().enumerate() {
        follow(&format!("follow[{i}]"), f)?;
    }
    Ok(())
}

fn key(at: &str, k: &Key) -> Result<(), Error> {
    time(&format!("{at}.t"), k.t)?;
    k.ease.check(at)?;
    name(&format!("{at}.bone"), &k.bone)?;
    k.space
        .as_deref()
        .map_or(Ok(()), |s| name(&format!("{at}.in"), s))?;
    if k.turn.is_empty() && k.by.is_none() && k.at.is_none() {
        let why = "does nothing: give \"turn\", \"move\" or \"at\"";
        return Err(Error::spec(at, why));
    }
    if k.by.is_some() && k.at.is_some() {
        let why = "\"move\" is an amount and \"at\" a position: give one of them";
        return Err(Error::spec(at, why));
    }
    if k.at.is_none() && (k.point.is_some() || !k.through.is_empty()) {
        let why = "\"point\" and \"through\" belong to a position: give \"at\" too";
        return Err(Error::spec(at, why));
    }
    for v in [k.by, k.at].into_iter().flatten() {
        vector(at, v)?;
    }
    way(at, k.point, &k.through)?;
    turns(at, &k.turn)
}

fn follow(at: &str, f: &Follow) -> Result<(), Error> {
    name(&format!("{at}.to"), &f.to)?;
    if f.bones.is_empty() || f.bones.len() > MAX_BONES {
        let why = format!("needs 1 to {MAX_BONES} bones");
        return Err(Error::spec(format!("{at}.bones"), why));
    }
    for b in &f.bones {
        name(&format!("{at}.bones"), b)?;
    }
    let from = f.from.unwrap_or(0.0);
    time(&format!("{at}.from"), from)?;
    if let Some(till) = f.till {
        time(&format!("{at}.till"), till)?;
        if till <= from {
            return Err(Error::spec(
                at,
                format!("ends at {till} s, not after {from} s"),
            ));
        }
    }
    let seat = f.seat.map_or(Ok(()), |s| time(&format!("{at}.seat"), s));
    seat
}

/// The turns of a key or a reach.
pub fn turns(at: &str, turns: &[Turn]) -> Result<(), Error> {
    if turns.len() > 8 {
        return Err(Error::spec(at, "has over 8 turns"));
    }
    for t in turns {
        within(&format!("{at}.turn.deg"), t.deg, -MAX_NUMBER, MAX_NUMBER)?;
        vector(&format!("{at}.turn.axis"), t.axis.0.to_array())?;
        if t.axis.0.length() < 1e-6 {
            return Err(Error::spec(format!("{at}.turn.axis"), "has no direction"));
        }
    }
    Ok(())
}

/// A point of a bone and the places it goes through.
pub fn way(at: &str, point: Option<[f64; 3]>, through: &[[f64; 3]]) -> Result<(), Error> {
    if through.len() > MAX_THROUGH {
        let why = format!("has over {MAX_THROUGH} places");
        return Err(Error::spec(format!("{at}.through"), why));
    }
    let all = point.iter().chain(through);
    all.copied().try_for_each(|v| vector(at, v))
}
