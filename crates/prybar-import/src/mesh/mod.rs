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

pub use bucket::Bucket;
pub use choice::build;
pub use node::triangles;
pub use primitive::solid;
pub use uv::placed;

use glam::DMat4;
use prybar_gltf::convention::Record;

use crate::flex::Flexes;
use crate::limits::{MAX_CORNERS, MAX_MATERIALS};
use crate::material::Slots;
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
    /// The materials met so far, and which mesh wears which.
    pub slots: Slots<'a>,
    pub flexes: Flexes,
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
        record: Option<&'a Record>,
    ) -> Self {
        let slots = Slots::new((&doc.gltf, tree), record, report);
        Context {
            doc,
            tree,
            space,
            skeleton,
            report,
            slots,
            flexes: Flexes::new(),
            joint: tree.nearest(|n| skeleton.of_node.contains_key(&n)),
            corners: 0,
            trimmed: 0,
            loose: 0,
        }
    }

    /// Stops a file with far too many materials before it fills the
    /// memory; near the limit the whole count is told at the end.
    fn slots_left(&self) -> Result<(), Error> {
        let most = MAX_MATERIALS * 128;
        if self.slots.count() > most {
            let why = format!("The skins of the model change over {most} meshes apart, Source allows {MAX_MATERIALS}");
            return Err(Error::Limit(why));
        }
        Ok(())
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
}
