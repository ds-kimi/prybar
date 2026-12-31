use crate::{Result, ServiceError};
use prybar_anim::{Spec, MAX_BYTES};
use std::borrow::Cow;
use std::io::Read;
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

    pub(super) fn read(&self) -> Result<Spec> {
        Spec::parse(&self.json()?).map_err(|e| ServiceError::invalid(self.label(), e))
    }

    /// A file is read no further than a spec may be long.
    pub(super) fn json(&self) -> Result<Cow<'_, [u8]>> {
        let path = match self {
            SpecInput::File(path) => path,
            SpecInput::Text(_, json) => return Ok(json.into()),
        };
        let fail = |e: std::io::Error| match e.kind() {
            std::io::ErrorKind::NotFound => ServiceError::NotFound(path.display().to_string()),
            _ => ServiceError::io(path, e),
        };
        let file = std::fs::File::open(path).map_err(fail)?;
        let mut json = Vec::new();
        let mut some = file.take(MAX_BYTES as u64 + 1);
        some.read_to_end(&mut json).map_err(fail)?;
        Ok(json.into())
    }
}
