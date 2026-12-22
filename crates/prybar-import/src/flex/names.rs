use std::collections::HashMap;

use prybar_export::qc::ident;
use prybar_gltf::convention::MAX_NAME;

use crate::limits::{MAX_FLEXES, MAX_MOVES};
use crate::read::Mesh;
use crate::Error;

/// The flexes met so far. Shape keys of one name on several meshes are
/// one flex, as in Source.
pub struct Flexes {
    pub names: Vec<String>,
    index: HashMap<String, u16>,
    /// Shape key values that may still be read.
    room: usize,
}

impl Flexes {
    pub fn new() -> Self {
        Flexes {
            names: Vec::new(),
            index: HashMap::new(),
            room: MAX_MOVES,
        }
    }

    /// The flex of each of the first `count` shape keys of `mesh`.
    pub fn of(&mut self, mesh: &Mesh, count: usize) -> Result<Vec<u16>, Error> {
        let named = &mesh.extras["targetNames"];
        let mut out = Vec::new();
        for i in 0..count {
            let name = named[i].as_str().filter(|n| n.len() <= MAX_NAME);
            // The QC writer cleans names the same way, so two that would
            // meet there meet here.
            let name = match name.filter(|n| !n.is_empty()) {
                Some(name) => ident(name),
                None => format!("shape_{i}"),
            };
            let next = self.names.len();
            let known = self.index.entry(name.to_lowercase());
            let at = *known.or_insert_with(|| {
                self.names.push(name);
                next as u16
            });
            if self.names.len() > MAX_FLEXES {
                return Err(Error::Limit(format!(
                    "The model has over {MAX_FLEXES} shape keys, the most Source allows"
                )));
            }
            out.push(at);
        }
        Ok(out)
    }

    /// Counts `more` values against the cap.
    pub fn spend(&mut self, more: usize) -> Result<(), Error> {
        let left = self.room.checked_sub(more);
        self.room = left.ok_or_else(|| {
            Error::Limit("The shape keys hold too much data. Remove unused ones".into())
        })?;
        Ok(())
    }
}
