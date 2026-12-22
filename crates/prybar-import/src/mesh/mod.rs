//! The vertices and triangles of one body group choice.

mod bucket;
mod choice;
mod node;
mod primitive;
mod triangle;
mod uv;
mod vertex;
mod weights;
mod weld;

pub use choice::build;

use std::collections::HashMap;

use glam::DMat4;
use prybar_gltf::convention::{Names, Record};

use crate::body::Plain;
use crate::limits::MAX_CORNERS;
use crate::read::Doc;
use crate::report::ImportReport;
use crate::skeleton::Skeleton;
use crate::tree::Tree;
use crate::Error;

/// What every mesh is read against, and what reading them gathers.
pub struct Context<'a> {
    pub doc: &'a Doc,
    pub tree: &'a Tree,
    pub space: DMat4,
    pub skeleton: &'a Skeleton,
    pub report: &'a mut ImportReport,
    /// Undoes the numbers Blender adds to material names.
    plain: Plain<'a>,
    /// Names in use, so an invented one is not a real one.
    names: Names,
    /// Materials the file does not name, by index.
    unnamed: HashMap<Option<usize>, usize>,
    /// Material names in first-use order, and where each sits.
    pub materials: Vec<String>,
    pub material_of: HashMap<String, usize>,
    /// The joint each node hangs from.
    pub joint: Vec<Option<usize>>,
    /// Triangle corners read so far.
    pub corners: usize,
    /// Vertices whose weights were cut to three bones.
    pub trimmed: usize,
    /// Vertices that had no usable weight.
    pub loose: usize,
}

impl<'a> Context<'a> {
    pub fn new(
        (doc, tree): (&'a Doc, &'a Tree),
        space: DMat4,
        skeleton: &'a Skeleton,
        report: &'a mut ImportReport,
        record: Option<&Record>,
    ) -> Self {
        let recorded = record.into_iter().flat_map(|r| r.materials.keys());
        let real = doc.gltf.materials.iter().map(|m| m.name.as_str());
        let plain = Plain::new(real.clone(), recorded.cloned().collect());
        let mut names = Names::default();
        // As written and as shortened: the model holds the short one.
        real.for_each(|n| [n, plain.name(n)].iter().for_each(|n| names.reserve(n)));
        Context {
            plain,
            names,
            unnamed: HashMap::new(),
            doc,
            tree,
            space,
            skeleton,
            report,
            materials: Vec::new(),
            material_of: HashMap::new(),
            joint: tree.nearest(|n| skeleton.of_node.contains_key(&n)),
            corners: 0,
            trimmed: 0,
            loose: 0,
        }
    }

    /// Counts `more` triangle corners against the cap.
    fn spend(&mut self, more: usize) -> Result<(), Error> {
        self.corners = self.corners.saturating_add(more);
        if self.corners > MAX_CORNERS {
            let most = MAX_CORNERS / 3;
            let why =
                format!("The file has over {most} triangles, far more than Source can compile");
            return Err(Error::Limit(why));
        }
        Ok(())
    }

    /// The model material for glTF material `index`.
    fn material(&mut self, index: Option<usize>) -> usize {
        let list = &self.doc.gltf.materials;
        let name = index.and_then(|i| list.get(i)).map(|m| m.name.as_str());
        if let Some(name) = name.filter(|n| !n.is_empty()) {
            let name = self.plain.name(name);
            let next = self.materials.len();
            let at = *self.material_of.entry(name.to_owned()).or_insert(next);
            if at == next {
                self.materials.push(name.to_owned());
            }
            return at;
        }
        if let Some(&at) = self.unnamed.get(&index) {
            return at;
        }
        let name = index.map_or("no_material".into(), |i| format!("material_{i}"));
        self.materials.push(self.names.unique(&name, "material"));
        self.unnamed.insert(index, self.materials.len() - 1);
        self.materials.len() - 1
    }
}
