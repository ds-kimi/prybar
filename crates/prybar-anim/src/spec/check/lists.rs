use super::number::{name, time, vector, within};
use crate::spec::{Follow, Key, Spec};
use crate::{Error, MAX_BONES, MAX_NUMBER};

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
    if k.turn.len() > 8 {
        return Err(Error::spec(at, "has over 8 turns"));
    }
    for v in [k.by, k.at].into_iter().flatten() {
        vector(at, v)?;
    }
    for t in &k.turn {
        within(&format!("{at}.turn.deg"), t.deg, -MAX_NUMBER, MAX_NUMBER)?;
        vector(&format!("{at}.turn.axis"), t.axis.0.to_array())?;
        if t.axis.0.length() < 1e-6 {
            return Err(Error::spec(format!("{at}.turn.axis"), "has no direction"));
        }
    }
    Ok(())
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
