use super::number::within;
use crate::spec::Base;
use crate::{Error, MAX_NAME};

pub fn check(b: &Base) -> Result<(), Error> {
    if b.sequence.is_empty() || b.sequence.len() > MAX_NAME {
        return Err(Error::spec(
            "base.sequence",
            "is not the name of a sequence",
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
