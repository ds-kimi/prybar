//! The override folder (`--with`): searched before the model's own tree,
//! so built textures are previewed exactly as the game would mount them.

use super::{root, Place, Sources, Src};
use crate::{Result, ServiceError};
use std::path::Path;

impl Sources {
    /// `self` with `dir` searched first. `None` changes nothing, so every
    /// caller passes its option through unconditionally; check the folder
    /// once with [`Sources::check_override`] before building sources.
    pub fn with_override(mut self, dir: Option<&Path>) -> Sources {
        if let Some(dir) = dir {
            let over = root(Src::Folder(dir.to_path_buf()), Place::Override);
            self.roots.insert(0, over);
        }
        self
    }

    /// A missing override folder is an error: a typo would otherwise
    /// preview the stock textures and look like the edit had no effect.
    pub fn check_override(dir: Option<&Path>) -> Result<()> {
        match dir {
            Some(d) if !d.is_dir() => Err(ServiceError::NotFound(format!(
                "override folder {}",
                d.display()
            ))),
            _ => Ok(()),
        }
    }
}
