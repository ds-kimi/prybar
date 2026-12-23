use std::collections::HashMap;

use prybar_export::qc::ident;
use prybar_gltf::convention::{Names, MAX_NAME};

use crate::limits::{MAX_FLEXES, MAX_MOVES};
use crate::read::Mesh;
use crate::Error;

/// The flexes met so far. Shape keys of one name on several meshes are
/// one flex, as in Source.
pub struct Flexes {
    pub names: Vec<String>,
    /// Those that got a number, as the file and as the QC spell them.
    pub renamed: Vec<String>,
    taken: Names,
    /// By the file's own spelling, in lower case.
    index: HashMap<String, u16>,
    exact: HashMap<String, u16>,
    /// Shape key values that may still be read.
    room: usize,
}

impl Flexes {
    pub fn new() -> Self {
        Flexes {
            names: Vec::new(),
            renamed: Vec::new(),
            taken: Names::default(),
            index: HashMap::new(),
            exact: HashMap::new(),
            room: MAX_MOVES,
        }
    }

    /// The flex of each of the first `count` shape keys of `mesh`.
    pub fn of(&mut self, mesh: &Mesh, count: usize) -> Result<Vec<u16>, Error> {
        let named = &mesh.extras["targetNames"];
        let mut out = Vec::new();
        for i in 0..count {
            let name = named[i].as_str().filter(|n| n.len() <= MAX_NAME);
            let name = name.filter(|n| !n.is_empty()).map(str::to_owned);
            let name = name.unwrap_or_else(|| format!("shape_{i}"));
            // One mesh may have both `A` and `a`, which are two shapes.
            let low = self.index.get(&name.to_lowercase());
            let known = self.exact.get(&name).or(low).copied();
            let known = known.filter(|at| !out.contains(at));
            let at = known.unwrap_or_else(|| self.add(&name));
            if self.names.len() > MAX_FLEXES {
                return Err(Error::Limit(format!(
                    "The model has over {MAX_FLEXES} shape keys, the most Source allows"
                )));
            }
            out.push(at);
        }
        Ok(out)
    }

    /// A new flex. The QC writer cleans names the same way, so two that
    /// would meet there (all of Japanese is `_`) get a number here.
    fn add(&mut self, name: &str) -> u16 {
        let clean = ident(name);
        let own = self.taken.unique(&clean, "shape");
        if own != clean {
            self.renamed.push(format!("{name} -> {own}"));
        }
        let at = self.names.len() as u16;
        self.exact.entry(name.into()).or_insert(at);
        self.index.entry(name.to_lowercase()).or_insert(at);
        self.names.push(own);
        at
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
