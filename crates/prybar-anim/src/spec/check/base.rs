use super::number::within;
use crate::spec::Base;
use crate::{Error, MAX_JOINTS, MAX_NAME, MAX_NUMBER};

pub fn check(b: &Base) -> Result<(), Error> {
    if b.bvh.is_some() {
        file(b)?;
    } else if b.from.is_some() || b.till.is_some() || b.in_place || !b.map.is_empty() {
        let why = "from, till, map and in_place are for a \"bvh\" file";
        return Err(Error::spec("base", why));
    }
    if (b.sequence.is_empty() && b.bvh.is_none()) || b.sequence.len() > MAX_NAME {
        return Err(Error::spec(
            "base.sequence",
            "is not the name of a sequence, and there is no \"bvh\" file",
        ));
    }
    let given = [b.frame.is_some(), b.speed.is_some(), b.fit];
    if given.iter().filter(|g| **g).count() > 1 {
        let why = "frame, speed and fit exclude each other: \"frame\" is one still pose, \
                   \"speed\" and \"fit\" play the whole sequence";
        return Err(Error::spec("base", why));
    }
    if let Some(f) = b.frame {
        within("base.frame", f, 0.0, crate::MAX_FRAMES as f64)?;
    }
    b.speed
        .map_or(Ok(()), |s| within("base.speed", s, 0.01, 100.0))
}

/// What a motion file can have, and what only a sequence can.
fn file(b: &Base) -> Result<(), Error> {
    if !b.sequence.is_empty() || b.frame.is_some() {
        let why = "a \"bvh\" file is instead of a sequence and its frame: use from and till";
        return Err(Error::spec("base", why));
    }
    if b.map.len() > MAX_JOINTS {
        let why = format!("base.map has more than {MAX_JOINTS} entries");
        return Err(Error::Limit(why));
    }
    let from = b.from.unwrap_or(0.0);
    within("base.from", from, 0.0, MAX_NUMBER)?;
    b.till
        .map_or(Ok(()), |t| within("base.till", t, from, MAX_NUMBER))
}
