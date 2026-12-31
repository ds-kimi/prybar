//! What a call is given: a spec, and the motion file it may name.

mod motion;
#[cfg(test)]
mod tests;

use crate::{Result, ServiceError};
use prybar_anim::Spec;
use std::borrow::Cow;
use std::path::PathBuf;

/// Where a spec comes from.
#[derive(Debug, Clone, PartialEq)]
pub enum SpecInput {
    File(PathBuf),
    /// Written in the call itself: what to call it in errors, and its JSON.
    Text(String, Vec<u8>),
}

impl From<PathBuf> for SpecInput {
    fn from(path: PathBuf) -> Self {
        SpecInput::File(path)
    }
}

impl SpecInput {
    /// What errors and the project call it.
    pub fn label(&self) -> String {
        match self {
            SpecInput::File(path) => path.display().to_string(),
            SpecInput::Text(name, _) => name.clone(),
        }
    }

    /// With the motion file it names.
    pub(super) fn read(&self) -> Result<Spec> {
        let read = Spec::parse(&self.json()?);
        let mut spec = read.map_err(|e| ServiceError::invalid(self.label(), e))?;
        motion::attach(&mut spec, self)?;
        Ok(spec)
    }

    pub(super) fn json(&self) -> Result<Cow<'_, [u8]>> {
        match self {
            SpecInput::File(path) => motion::bounded(path).map(Cow::from),
            SpecInput::Text(_, json) => Ok(json.into()),
        }
    }
}
