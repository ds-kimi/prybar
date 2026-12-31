//! What can be told wrong without the model.

mod base;
mod chains;
mod face;
mod game;
mod limbs;
mod lists;
mod number;

use super::{End, Spec};
use crate::{
    Error, MAX_BONES, MAX_CHAINS, MAX_FOLLOWS, MAX_FPS, MAX_HANDS, MAX_KEYS, MAX_NAMES,
    MAX_REACHES, MAX_SECONDS,
};
use number::name;
pub(super) use number::within;

/// The length of each list, what is allowed and its name.
pub fn counts(lists: &[(usize, usize, &str)]) -> Result<(), Error> {
    for &(n, max, what) in lists {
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
        counts(&[
            (self.keys.len(), MAX_KEYS, "keys"),
            (self.follow.len(), MAX_FOLLOWS, "follow"),
            (self.names.len(), MAX_NAMES, "names"),
            (self.weights.len(), MAX_BONES, "weights"),
            (self.reach.len(), MAX_REACHES, "reach"),
            (self.hand.len(), MAX_HANDS, "hand"),
            (self.chain.len(), MAX_CHAINS, "chain"),
        ])?;
        own_name(&self.name)?;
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
        short_names(self)?;
        self.base.as_ref().map_or(Ok(()), base::check)?;
        game::check(self)?;
        lists::check(self)?;
        limbs::check(self)?;
        chains::check(self)
    }
}

fn own_name(own: &str) -> Result<(), Error> {
    name("name", own)?;
    if own.contains(['"', '\\', '/', '\n', '\r']) {
        let why = "a sequence name cannot hold quotes, slashes or line breaks";
        return Err(Error::spec("name", why));
    }
    Ok(())
}

fn short_names(spec: &Spec) -> Result<(), Error> {
    for (short, bone) in &spec.names {
        name("names", short)?;
        name(&format!("names.{short}"), bone)?;
        if ["model", "parent"].contains(&short.as_str()) {
            let why = format!("{short:?} already means something, pick another name");
            return Err(Error::spec("names", why));
        }
    }
    Ok(())
}
