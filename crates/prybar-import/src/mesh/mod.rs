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
use prybar_gltf::convention::Record;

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
    /// Material names in first-use order, and where each sits.
    pub materials: Vec<String>,
    pub material_of: HashMap<String, usize>,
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
        let names = doc.gltf.materials.iter().map(|m| m.name.as_str());
        Context {
            plain: Plain::new(names, recorded.cloned().collect()),
            doc,
            tree,
            space,
            skeleton,
            report,
            materials: Vec::new(),
            material_of: HashMap::new(),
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
        let name = name.filter(|n| !n.is_empty());
        let name = name.map(|n| self.plain.name(n).to_owned());
        let name = name.unwrap_or_else(|| match index {
            Some(i) => format!("material_{i}"),
            None => "no_material".into(),
        });
        if let Some(&at) = self.material_of.get(&name) {
            return at;
        }
        self.materials.push(name.clone());
        self.material_of.insert(name, self.materials.len() - 1);
        self.materials.len() - 1
    }
}
