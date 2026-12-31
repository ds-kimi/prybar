//! What can be told wrong without the model.

mod game;
mod lists;
mod number;

use super::{Base, End, Spec};
use crate::{Error, MAX_FOLLOWS, MAX_FPS, MAX_KEYS, MAX_NAME, MAX_NAMES, MAX_SECONDS};
use number::{name, within};

pub fn counts(keys: usize, follows: usize, names: usize) -> Result<(), Error> {
    for (n, max, what) in [
        (keys, MAX_KEYS, "keys"),
        (follows, MAX_FOLLOWS, "follow"),
        (names, MAX_NAMES, "names"),
    ] {
        if n > max {
            let why = format!("{what} has {n} entries, at most {max} are allowed");
            return Err(Error::Limit(why));
        }
    }
    Ok(())
}

impl Spec {
    /// Checks every number and name. [`Spec::parse`] and
    /// [`bake`](crate::bake()) do it on their own.
    pub fn check(&self) -> Result<(), Error> {
        counts(self.keys.len(), self.follow.len(), self.names.len())?;
        name("name", &self.name)?;
        if self.name.contains(['"', '\\', '/', '\n', '\r']) {
            let why = "a sequence name cannot hold quotes, slashes or line breaks";
            return Err(Error::spec("name", why));
        }
        if let Some(s) = self.seconds {
            within("seconds", s, 1.0 / MAX_FPS, MAX_SECONDS)?;
        }
        if let Some(f) = self.fps {
            within("fps", f, 1.0, MAX_FPS)?;
        }
        if self.looping && self.end == End::Base {
            let why = "a loop already ends as it starts: remove \"end\"";
            return Err(Error::spec("end", why));
        }
        for (short, bone) in &self.names {
            name("names", short)?;
            name(&format!("names.{short}"), bone)?;
            if ["model", "parent"].contains(&short.as_str()) {
                let why = format!("{short:?} already means something, pick another name");
                return Err(Error::spec("names", why));
            }
        }
        self.base.as_ref().map_or(Ok(()), base)?;
        game::check(self)?;
        lists::check(self)
    }
}

fn base(b: &Base) -> Result<(), Error> {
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
